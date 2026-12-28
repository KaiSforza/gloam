//! What burning, throwing and discarding incense does in a fight.

use super::{ActionError, Combat, CostUntil, Phase};
use crate::card::{CardId, CardKind};
use crate::character::Character;
use crate::event::{Combatant, Event};
use crate::incense::{IncenseId, Reach};

impl Combat {
    /// Burn the incense in `slot`, or throw it at `target`. Only on your turn.
    pub(super) fn use_incense(
        &mut self,
        slot: usize,
        target: Option<usize>,
    ) -> Result<(), ActionError> {
        if self.phase != Phase::PlayerTurn {
            return Err(ActionError::WrongPhase);
        }
        self.fire_incense(slot, target, false)
    }

    /// Do what burning or throwing the incense in `slot` does, but keep it in its slot
    /// (Second Breath). Only on your turn.
    pub(super) fn use_incense_kept(
        &mut self,
        slot: usize,
        target: Option<usize>,
    ) -> Result<(), ActionError> {
        if !matches!(self.phase, Phase::PlayerTurn | Phase::PickingIncense) {
            return Err(ActionError::WrongPhase);
        }
        self.fire_incense(slot, target, true)
    }

    /// Whether Second Breath has something to use again: any incense but one aimed at
    /// Mush.
    pub(super) fn has_reusable_incense(&self) -> bool {
        self.incense
            .iter()
            .flatten()
            .any(|id| id.reach() != Reach::Ally)
    }

    /// Roll an incense for this character into the first free slot. `None` when all the
    /// slots are full (or there is no character to roll for).
    pub(crate) fn grant_incense(&mut self) -> Option<IncenseId> {
        let character = self.character?;
        let slot = self.incense.iter().position(Option::is_none)?;
        let id = IncenseId::roll(character, &mut self.rng_shuffle);
        self.incense[slot] = Some(id);
        Some(id)
    }

    /// Ask the player to pick a held incense (Second Breath); a throw goes at `target`.
    pub(crate) fn begin_incense_pick(&mut self, target: Option<usize>) {
        if self.has_reusable_incense() {
            self.incense_target = target;
            self.phase = Phase::PickingIncense;
        }
    }

    pub(super) fn pick_incense(&mut self, slot: usize) -> Result<(), ActionError> {
        if self.phase != Phase::PickingIncense {
            return Err(ActionError::WrongPhase);
        }
        let id = self
            .incense
            .get(slot)
            .copied()
            .flatten()
            .ok_or(ActionError::NoIncense)?;
        // Seedling Incense is aimed at Mush: it can't be chosen.
        if id.reach() == Reach::Ally {
            return Err(ActionError::NoMush);
        }
        // The enemy the card was played on may have died since (an on-exhaust relic):
        // a throw goes at the first living enemy instead, so the screen never dead-ends.
        let target = self
            .incense_target
            .filter(|&e| self.enemies.get(e).is_some_and(|e| e.is_alive()))
            .or_else(|| self.living_enemies().first().copied());
        // Check the aim first, so a refusal leaves the pick screen up.
        self.aim_incense(id, target)?;
        self.incense_target = None;
        // Fire first, then leave the screen: the effect may open another one.
        self.use_incense_kept(slot, target)?;
        if self.phase == Phase::PickingIncense {
            self.phase = Phase::PlayerTurn;
        }
        Ok(())
    }

    /// Where `id` goes, or why it can't be used now.
    fn aim_incense(
        &self,
        id: IncenseId,
        target: Option<usize>,
    ) -> Result<Option<usize>, ActionError> {
        match id.reach() {
            Reach::Enemy => {
                let enemy = target.ok_or(ActionError::NeedsTarget)?;
                if !self.enemies.get(enemy).is_some_and(|e| e.is_alive()) {
                    return Err(ActionError::BadTarget);
                }
                Ok(Some(enemy))
            }
            Reach::Ally => {
                if self.mush().is_none() {
                    return Err(ActionError::NoMush);
                }
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    fn fire_incense(
        &mut self,
        slot: usize,
        target: Option<usize>,
        keep: bool,
    ) -> Result<(), ActionError> {
        let id = self
            .incense
            .get(slot)
            .copied()
            .flatten()
            .ok_or(ActionError::NoIncense)?;
        let thrown_at = self.aim_incense(id, target)?;
        if !keep {
            self.incense[slot] = None;
        }
        self.events.push(Event::IncenseUsed {
            id,
            slot,
            target: thrown_at,
        });
        id.def().take_effect(self, thrown_at);
        self.check_end();
        Ok(())
    }

    /// Throw the incense in `slot` away unused. Allowed whenever it is your side's turn,
    /// including while you are choosing cards to discard.
    pub(super) fn discard_incense(&mut self, slot: usize) -> Result<(), ActionError> {
        if !matches!(self.phase, Phase::PlayerTurn | Phase::Discarding { .. }) {
            return Err(ActionError::WrongPhase);
        }
        let id = self
            .incense
            .get(slot)
            .copied()
            .flatten()
            .ok_or(ActionError::NoIncense)?;
        self.incense[slot] = None;
        self.events.push(Event::IncenseDiscarded { id, slot });
        Ok(())
    }

    /// Heal you, never past your max HP.
    pub(crate) fn heal_player(&mut self, amount: i32) {
        let healed = amount.min(self.player.max_hp - self.player.hp).max(0);
        if healed > 0 {
            self.player.hp += healed;
            self.events.push(Event::Healed { amount: healed });
        }
    }

    /// Damage that is not an attack: Strength and Weak don't change it, Block does.
    pub(crate) fn hurt_every_enemy(&mut self, amount: i32) {
        for enemy in self.living_enemies() {
            if self.enemies[enemy].is_alive() {
                self.hit(Combatant::Enemy(enemy), amount, false);
            }
        }
    }

    /// Offer three different cards of `kind` from the character's pool; the player takes
    /// one into their hand for this combat.
    pub(crate) fn offer_cards(&mut self, kind: CardKind) {
        let Some(character) = self.character else {
            return;
        };
        let mut pool: Vec<CardId> = CardId::reward_pool_for(character)
            .into_iter()
            .filter(|c| c.def().kind == kind)
            .collect();
        self.rng_shuffle.shuffle(&mut pool);
        if let [a, b, c, ..] = pool[..] {
            self.phase = Phase::Choosing { choices: [a, b, c] };
        }
    }

    /// Offer three different cards from the pools of the other characters (Borrowed
    /// Hand). The one taken costs 0 this turn. Cards that need Mush are skipped unless
    /// you are the Witch.
    pub(crate) fn offer_borrowed_cards(&mut self) {
        let mut pool: Vec<CardId> = CardId::REWARD_POOL
            .into_iter()
            .filter(|c| {
                c.character()
                    .is_some_and(|owner| Some(owner) != self.character)
            })
            .filter(|c| self.character == Some(Character::Witch) || !c.def().requires_mush())
            .collect();
        self.rng_shuffle.shuffle(&mut pool);
        if let [a, b, c, ..] = pool[..] {
            self.phase = Phase::Choosing { choices: [a, b, c] };
            self.offer_is_free = true;
        }
    }

    /// Upgrade every card in hand until the fight ends (Temper). Status cards, Curses and
    /// cards already upgraded are left alone. The deck is not touched.
    pub(crate) fn upgrade_hand_for_fight(&mut self) {
        for card in &mut self.hand {
            if card.card_ref().upgradable() {
                card.upgraded = true;
            }
        }
    }

    /// Take one of the cards an incense offered.
    pub(super) fn choose_offered_card(&mut self, index: usize) -> Result<(), ActionError> {
        let Phase::Choosing { choices } = self.phase else {
            return Err(ActionError::WrongPhase);
        };
        let card = *choices.get(index).ok_or(ActionError::BadHandIndex)?;
        self.phase = Phase::PlayerTurn;
        let free = std::mem::take(&mut self.offer_is_free);
        let before = self.hand.len();
        self.add_to_hand(card);
        if free && self.hand.len() > before {
            let uid = self.hand[before].uid;
            self.cut_cost(uid, i32::MAX / 2, CostUntil::EndOfTurn);
        }
        Ok(())
    }
}
