//! The parts of a fight that relics reach into: shaving hits, capping a turn's losses,
//! and making or moving random cards.

use super::{Combat, CostUntil, MAX_HAND};
use crate::card::{Card, CardDef, CardId, CardKind, CardRarity, gray_choice};
use crate::event::{Combatant, Event};
use crate::status::Status;

impl Combat {
    /// The card as it is in this fight: what it prints, plus anything a relic made of this
    /// one card (Ethereal from Dust Mote, exhausting from Lucky Folio).
    pub fn def_of(&self, card: &Card) -> CardDef {
        let mut def = card.def();
        def.exhaust |= self.exhaust_uids.contains(&card.uid);
        def.ethereal |= self.ethereal_uids.contains(&card.uid);
        def
    }

    /// What `loss` HP off you comes to once relics have had their say: Pewter Rod shaves a
    /// hit that got past your Block (`reducible`), Sagging Plate stops the enemy phase
    /// from taking more than its cap in total.
    pub(super) fn player_hp_loss(&mut self, loss: i32, reducible: bool) -> i32 {
        let mut loss = loss;
        if reducible {
            loss = self.shave_hit(loss);
        }
        if self.in_enemy_phase && loss > 0 {
            for relic in self.relics.clone() {
                if let Some(cap) = relic.def().enemy_turn_hp_cap() {
                    let room = (cap - self.enemy_phase_hp_lost).max(0);
                    if loss > room {
                        loss = room;
                        self.relic_triggered(relic);
                    }
                }
            }
            self.enemy_phase_hp_lost += loss;
        }
        loss
    }

    /// Last Stand: an enemy hit that would kill you (after relics have shaved it) leaves you
    /// at 1 HP instead, and is spent. Your own HP loss is not guarded.
    pub(super) fn last_stand(&mut self, loss: i32) -> i32 {
        if !self.in_enemy_hit
            || self.player.statuses.get(Status::LastStand) <= 0
            || loss < self.player.hp
        {
            return loss;
        }
        self.events.push(Event::PowerTriggered {
            status: Status::LastStand,
        });
        let stacks = self.player.statuses.get(Status::LastStand);
        self.apply_status(Combatant::Player, Status::LastStand, -stacks);
        (self.player.hp - 1).max(0)
    }

    /// A hit that got past your Block, `leak` HP of it, after Pewter Rod and the like.
    pub(super) fn shave_hit(&mut self, leak: i32) -> i32 {
        let mut leak = leak;
        for relic in self.relics.clone() {
            let cut = relic.def().hit_reduction();
            if cut > 0 && leak > 0 {
                leak = (leak - cut).max(0);
                self.relic_triggered(relic);
            }
        }
        leak
    }

    /// Hit you without letting relics shave it again (an attack that has already been
    /// shaved on its way through Mush).
    pub(super) fn hit_player_unshaved(&mut self, amount: i32) {
        self.hit_with(Combatant::Player, amount, false, false);
    }

    /// A random enemy that is still standing.
    pub(crate) fn random_living_enemy(&mut self) -> Option<usize> {
        let living = self.living_enemies();
        if living.is_empty() {
            return None;
        }
        let at = self.rng_shuffle.below(living.len() as u32) as usize;
        Some(living[at])
    }

    /// A random card out of the character's pool (the cards a reward can offer).
    fn random_pool_card(&mut self) -> Option<CardId> {
        let character = self.character?;
        let pool: Vec<CardId> = CardRarity::OFFERED
            .iter()
            .flat_map(|&rarity| CardId::of_rarity(rarity, character))
            .collect();
        if pool.is_empty() {
            return None;
        }
        let at = self.rng_shuffle.below(pool.len() as u32) as usize;
        Some(pool[at])
    }

    /// Lucky Folio: a random card in your hand that costs nothing and exhausts when played.
    pub(crate) fn add_free_exhausting_card(&mut self) -> bool {
        let Some(id) = self.random_pool_card() else {
            return false;
        };
        let card = self.new_card(id);
        self.cut_cost(card.uid, 99, CostUntil::EndOfCombat);
        self.exhaust_uids.push(card.uid);
        if self.hand.len() < MAX_HAND {
            self.hand.push(card);
        } else {
            self.discard.push(card);
        }
        self.events.push(Event::CardAdded { card });
        true
    }

    /// Bone Chime: a random gray card in your hand for this fight (in the discard pile if the
    /// hand is full). It is only in the fight: the deck is not touched.
    pub(crate) fn add_random_gray_card_to_hand(&mut self) -> bool {
        let Some(id) = gray_choice(&mut self.rng_shuffle, 1).first().copied() else {
            return false;
        };
        self.add_to_hand(id);
        true
    }

    /// Dust Mote: a random card slipped into the draw pile that is lost unless you play
    /// it the turn it comes to your hand.
    pub(crate) fn add_ethereal_card_to_draw(&mut self) -> bool {
        let Some(id) = self.random_pool_card() else {
            return false;
        };
        let card = self.new_card(id);
        self.ethereal_uids.push(card.uid);
        let at = self.rng_shuffle.below(self.draw.len() as u32 + 1) as usize;
        self.draw.insert(at, card);
        self.events.push(Event::CardAdded { card });
        true
    }

    /// Chime of Chance: a random card (never a Status or Curse) from your discard pile
    /// comes back to your hand. Nothing happens if the hand is full or no card qualifies.
    pub(crate) fn return_card_from_discard(&mut self) -> bool {
        if self.hand.len() >= MAX_HAND {
            return false;
        }
        let candidates: Vec<usize> = self
            .discard
            .iter()
            .enumerate()
            .filter(|(_, c)| !matches!(c.def().kind, CardKind::StatusCard | CardKind::Curse))
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            return false;
        }
        let pick = candidates[self.rng_shuffle.below(candidates.len() as u32) as usize];
        let card: Card = self.discard.remove(pick);
        self.hand.push(card);
        self.events.push(Event::CardDrawn { card });
        true
    }

    /// Tally Stick: Dexterity until the end of this turn.
    pub(crate) fn gain_dexterity_this_turn(&mut self, amount: i32) {
        self.temp_dexterity += amount;
        self.apply_status(Combatant::Player, Status::Dexterity, amount);
    }
}
