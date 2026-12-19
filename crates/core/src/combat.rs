//! The combat state machine.
//!
//! Drive it with [`Combat::apply`]; each call returns the [`Event`]s that
//! happened. All randomness comes from the two RNG streams it owns.

use crate::card::{Card, CardDef, CardId, CardKind, CardRef, CardTarget, Effect};
use crate::enemy::{AiCtx, Enemy, EnemyKind, EnemyMove, MoveAction};
use crate::event::{Combatant, Event};
use crate::relic::{Relic, RelicId};
use crate::seed::{Rng, Seed, Stream};
use crate::status::{Status, Statuses};
use std::mem;

pub const HAND_SIZE: u32 = 5;
pub const MAX_HAND: usize = 10;
pub const ENERGY_PER_TURN: i32 = 3;
/// The most enemies that can be on the field at once.
pub const MAX_ENEMIES: usize = 4;

/// How long a cut to a card's cost lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostUntil {
    EndOfTurn,
    EndOfCombat,
}

/// A card that costs less (told apart by its uid, so the cut follows it between piles).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CostCut {
    pub uid: u32,
    pub amount: i32,
    pub until: CostUntil,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    pub energy: i32,
    pub statuses: Statuses,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    PlayerTurn,
    /// The player must discard `count` more cards from hand.
    Discarding {
        count: u32,
    },
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    PlayCard {
        hand_index: usize,
        target: Option<usize>,
    },
    Discard {
        hand_index: usize,
    },
    EndTurn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    WrongPhase,
    BadHandIndex,
    NotEnoughEnergy,
    NeedsTarget,
    BadTarget,
    /// The card can't be played (a status card like Burn).
    Unplayable,
}

/// What an enemy is about to do, with damage already adjusted for statuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Intent {
    /// (damage per hit, number of hits)
    pub attack: Option<(i32, u32)>,
    pub block: bool,
    pub debuff: bool,
    pub buff: bool,
    /// Takes a card from your hand.
    pub steal: bool,
    /// Brings in another enemy.
    pub summon: bool,
}

#[derive(Clone, Debug)]
pub struct Combat {
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub hand: Vec<Card>,
    /// Top of the draw pile is the end of the vec.
    pub draw: Vec<Card>,
    pub discard: Vec<Card>,
    pub exhaust: Vec<Card>,
    /// Power cards played this fight. They stay out of every pile.
    pub in_play: Vec<Card>,
    pub phase: Phase,
    pub turn: u32,
    pub relics: Vec<RelicId>,
    /// Energy at the start of each turn, before relics: set by the character.
    pub base_energy: i32,
    rng_shuffle: Rng,
    rng_ai: Rng,
    pending_discard: u32,
    /// Whetstone Chip has been used this fight.
    pub(crate) whetstone_used: bool,
    /// Extra damage for every hit of the card being played.
    pub(crate) bonus_damage: i32,
    /// Enemies killed so far this fight.
    pub kills: u32,
    /// The enemies the fight began with (slots later refill with summons).
    pub opened_with: Vec<EnemyKind>,
    /// Cutpurse's Glove has drawn this turn.
    pub(crate) glove_used: bool,
    /// Enemies to bring into dead slots once the current action settles.
    /// The flag says whether the newcomer is a minion.
    pub(crate) pending_spawns: Vec<(usize, EnemyKind, bool)>,
    /// The enemies are taking their turns.
    in_enemy_phase: bool,
    /// Cards to draw fewer at the start of the next turn.
    draw_penalty: u32,
    /// Energy that arrives at the start of the next turn, on top of the usual.
    pub next_turn_energy: i32,
    /// Cuts to single cards' costs.
    pub cost_cuts: Vec<CostCut>,
    /// The next card played this turn costs this much less.
    pub next_card_cut: i32,
    /// Cards played this turn, counting the one being played once it is paid for.
    pub cards_played: u32,
    /// How many cards the last card that exhausted the hand took.
    pub(crate) exhausted_by_card: u32,
    /// What the card being played cost.
    pub(crate) cost_paid: i32,
    /// uid for the next card created during the fight.
    next_uid: u32,
    pub(crate) events: Vec<Event>,
}

/// Outgoing attack damage after Strength, Weak and the target's Vulnerable.
pub fn calc_attack(base: i32, attacker: &Statuses, defender: &Statuses) -> i32 {
    let d = (base + attacker.get(Status::Strength)).max(0);
    let (mut num, mut den) = (1, 1);
    if attacker.get(Status::Weak) > 0 {
        num *= 3;
        den *= 4;
    }
    if defender.get(Status::Vulnerable) > 0 {
        num *= 3;
        den *= 2;
    }
    d * num / den
}

/// Block gained after Dexterity and Frail.
pub fn calc_block(base: i32, who: &Statuses) -> i32 {
    let b = (base + who.get(Status::Dexterity)).max(0);
    if who.get(Status::Frail) > 0 {
        b * 3 / 4
    } else {
        b
    }
}

impl Combat {
    /// Start a fight. `fight_index` makes each fight in a run use its own
    /// RNG sequences.
    pub fn new<D: Into<CardRef> + Copy>(
        seed: Seed,
        fight_index: u32,
        deck: &[D],
        player_hp: i32,
        player_max_hp: i32,
        enemies: &[EnemyKind],
    ) -> Combat {
        Self::with_relics(
            seed,
            fight_index,
            deck,
            player_hp,
            player_max_hp,
            enemies,
            &[],
        )
    }

    /// Like [`Combat::new`], with the player's relics in effect.
    pub fn with_relics<D: Into<CardRef> + Copy>(
        seed: Seed,
        fight_index: u32,
        deck: &[D],
        player_hp: i32,
        player_max_hp: i32,
        enemies: &[EnemyKind],
        relics: &[RelicId],
    ) -> Combat {
        Self::with_base_energy(
            seed,
            fight_index,
            deck,
            player_hp,
            player_max_hp,
            enemies,
            relics,
            ENERGY_PER_TURN,
        )
    }

    /// Like [`Combat::with_relics`], for a character whose energy per turn is
    /// `base_energy` (before relics).
    #[allow(clippy::too_many_arguments)]
    pub fn with_base_energy<D: Into<CardRef> + Copy>(
        seed: Seed,
        fight_index: u32,
        deck: &[D],
        player_hp: i32,
        player_max_hp: i32,
        enemies: &[EnemyKind],
        relics: &[RelicId],
        base_energy: i32,
    ) -> Combat {
        let mut rng_shuffle = seed.stream_n(Stream::Combat, fight_index);
        let mut rng_ai = seed.stream_n(Stream::EnemyAi, fight_index);
        let mut rng_setup = seed.stream_n(Stream::Encounters, fight_index);

        let mut draw: Vec<Card> = deck
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                let c: CardRef = c.into();
                Card {
                    uid: i as u32,
                    id: c.id,
                    upgraded: c.upgraded,
                }
            })
            .collect();
        rng_shuffle.shuffle(&mut draw);
        // Innate cards go on top of the draw pile (the end of the vec), so
        // they are in the opening hand.
        let (innate, mut rest): (Vec<Card>, Vec<Card>) =
            draw.into_iter().partition(|c| c.def().innate);
        rest.extend(innate);
        let draw = rest;
        let next_uid = deck.len() as u32;

        let opened_with = enemies.to_vec();
        let enemies = enemies
            .iter()
            .map(|&kind| {
                let (lo, hi) = kind.hp_range();
                let hp = rng_setup.range(lo, hi);
                Enemy {
                    kind,
                    hp,
                    max_hp: hp,
                    block: 0,
                    statuses: Statuses::default(),
                    intent: kind.first_move(&mut rng_ai),
                    turns: 0,
                    stolen: None,
                    phase: 1,
                    minion: false,
                }
            })
            .collect();

        let mut c = Combat {
            player: Player {
                hp: player_hp,
                max_hp: player_max_hp,
                block: 0,
                energy: 0,
                statuses: Statuses::default(),
            },
            enemies,
            hand: Vec::new(),
            draw,
            discard: Vec::new(),
            exhaust: Vec::new(),
            in_play: Vec::new(),
            phase: Phase::PlayerTurn,
            turn: 0,
            relics: relics.to_vec(),
            base_energy,
            rng_shuffle,
            rng_ai,
            pending_discard: 0,
            whetstone_used: false,
            bonus_damage: 0,
            kills: 0,
            opened_with,
            glove_used: false,
            pending_spawns: Vec::new(),
            in_enemy_phase: false,
            draw_penalty: 0,
            next_turn_energy: 0,
            cost_cuts: Vec::new(),
            next_card_cut: 0,
            cards_played: 0,
            exhausted_by_card: 0,
            cost_paid: 0,
            next_uid,
            events: Vec::new(),
        };
        c.each_relic(|r, c| r.on_combat_start(c));
        if c.player.hp <= 0 && c.check_end() {
            return c;
        }
        c.start_player_turn();
        c
    }

    pub fn has_relic(&self, relic: RelicId) -> bool {
        self.relics.contains(&relic)
    }

    /// Run a hook of every relic held, in the order they were picked up.
    fn each_relic(&mut self, hook: impl Fn(&dyn Relic, &mut Combat)) {
        for id in self.relics.clone() {
            hook(id.def(), self);
        }
    }

    pub(crate) fn relic_triggered(&mut self, relic: RelicId) {
        self.events.push(Event::RelicTriggered { relic });
    }

    /// Events produced by [`Combat::new`] (the opening draw). Later events
    /// are returned from [`Combat::apply`].
    pub fn take_events(&mut self) -> Vec<Event> {
        mem::take(&mut self.events)
    }

    pub fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost)
    }

    pub fn card_def(&self, hand_index: usize) -> Option<CardDef> {
        self.hand.get(hand_index).map(|c| c.def())
    }

    pub fn can_play(&self, hand_index: usize) -> bool {
        self.phase == Phase::PlayerTurn
            && self
                .hand
                .get(hand_index)
                .is_some_and(|c| !c.def().unplayable && self.cost_of(c) <= self.player.energy)
    }

    /// What a card costs to play right now: its printed cost, plus what relics and
    /// statuses say, less the cuts on it and the next-card discount; never below 0.
    pub fn cost_of(&self, card: &Card) -> i32 {
        let def = card.def();
        if def.x_cost {
            return 0;
        }
        let relics: i32 = self
            .relics
            .iter()
            .map(|r| r.def().cost_modifier(self, &def))
            .sum();
        let statuses: i32 = self
            .player
            .statuses
            .iter()
            .map(|(s, n)| s.spec().cost_modifier(n, &def))
            .sum();
        let cuts: i32 = self
            .cost_cuts
            .iter()
            .filter(|x| x.uid == card.uid)
            .map(|x| x.amount)
            .sum();
        let played = if def.cheaper_per_play {
            self.cards_played as i32
        } else {
            0
        };
        (def.cost + relics + statuses - cuts - self.next_card_cut - played).max(0)
    }

    /// Make the card with this uid cost less until the end of the turn or the combat.
    pub fn cut_cost(&mut self, uid: u32, amount: i32, until: CostUntil) {
        self.cost_cuts.push(CostCut { uid, amount, until });
    }

    pub fn living_enemies(&self) -> Vec<usize> {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_alive())
            .map(|(i, _)| i)
            .collect()
    }

    pub fn intent(&self, enemy: usize) -> Intent {
        self.intent_for(enemy, self.enemies[enemy].intent)
    }

    /// The energy you start each turn with.
    pub fn energy_per_turn(&self) -> i32 {
        self.base_energy
            + self
                .relics
                .iter()
                .map(|r| r.def().energy_bonus())
                .sum::<i32>()
    }

    /// What `mv` would look like as `enemy`'s intent (damage adjusted for
    /// the statuses in play now).
    pub fn intent_for(&self, enemy: usize, mv: EnemyMove) -> Intent {
        let e = &self.enemies[enemy];
        let mut intent = Intent {
            attack: None,
            block: false,
            debuff: false,
            buff: false,
            steal: false,
            summon: false,
        };
        for a in mv.actions() {
            match a {
                MoveAction::Attack { damage, hits } => {
                    let d = calc_attack(damage, &e.statuses, &self.player.statuses);
                    intent.attack = Some((d, hits));
                }
                MoveAction::Block(_) => intent.block = true,
                MoveAction::Debuff { .. } => intent.debuff = true,
                MoveAction::Buff { .. } | MoveAction::BuffAllies { .. } => intent.buff = true,
                MoveAction::AddCard { .. } => intent.debuff = true,
                MoveAction::Steal => intent.steal = true,
                MoveAction::Summon(_) => intent.summon = true,
            }
        }
        intent
    }

    /// For each enemy, whether its attack (if it has one) gets past your Block
    /// when the enemies act. They go left to right and each hit uses up Block,
    /// so with 5 Block and two 5-damage attacks only the second gets through.
    /// Enemies that are stunned or dead don't attack.
    pub fn attacks_getting_through(&self) -> Vec<bool> {
        let mut block = self.player.block;
        (0..self.enemies.len())
            .map(|i| {
                let e = &self.enemies[i];
                if !e.is_alive() || self.is_stunned(i) {
                    return false;
                }
                let Some((damage, hits)) = self.intent_for(i, e.intent).attack else {
                    return false;
                };
                let total = damage * hits as i32;
                let through = total > block;
                block = (block - total).max(0);
                through
            })
            .collect()
    }

    /// Perform an action. On error nothing changes.
    pub fn apply(&mut self, action: Action) -> Result<Vec<Event>, ActionError> {
        match action {
            Action::PlayCard { hand_index, target } => self.play_card(hand_index, target)?,
            Action::Discard { hand_index } => self.discard_choice(hand_index)?,
            Action::EndTurn => self.end_turn()?,
        }
        Ok(mem::take(&mut self.events))
    }

    // ---- player actions -------------------------------------------------

    fn play_card(&mut self, idx: usize, target: Option<usize>) -> Result<(), ActionError> {
        if self.phase != Phase::PlayerTurn {
            return Err(ActionError::WrongPhase);
        }
        let card = *self.hand.get(idx).ok_or(ActionError::BadHandIndex)?;
        let def = card.def();
        if def.unplayable {
            return Err(ActionError::Unplayable);
        }
        // An X card spends everything; X is that much plus what relics add.
        let cost = if def.x_cost {
            self.player.energy
        } else {
            self.cost_of(&card)
        };
        if cost > self.player.energy {
            return Err(ActionError::NotEnoughEnergy);
        }
        let x = cost + self.relics.iter().map(|r| r.def().x_bonus()).sum::<i32>();
        let targets: Vec<usize> = match def.target {
            CardTarget::Enemy => {
                let t = target.ok_or(ActionError::NeedsTarget)?;
                if !self.enemies.get(t).is_some_and(Enemy::is_alive) {
                    return Err(ActionError::BadTarget);
                }
                vec![t]
            }
            CardTarget::AllEnemies => self.living_enemies(),
            CardTarget::None => vec![],
        };

        self.hand.remove(idx);
        self.player.energy -= cost;
        self.cost_paid = cost;
        self.cards_played += 1;
        if !def.x_cost {
            self.next_card_cut = 0;
        }
        self.events.push(Event::EnergyChanged {
            energy: self.player.energy,
        });
        self.events.push(Event::CardPlayed {
            card,
            target: targets
                .first()
                .copied()
                .filter(|_| def.target == CardTarget::Enemy),
        });

        self.each_relic(|r, c| r.on_card_played(c, &def));

        let repeats = if def.x_cost && def.x_repeats {
            x.max(0)
        } else {
            1
        };
        for _ in 0..repeats {
            for effect in &def.effects {
                self.resolve_effect(*effect, &targets);
            }
        }
        self.bonus_damage = 0;

        // Where the card goes: powers stay in play, exhausting cards leave
        // the fight, everything else is discarded (not "discarded" in the
        // sense that triggers discard effects).
        if def.kind == CardKind::Power {
            self.in_play.push(card);
        } else if def.exhaust {
            self.exhaust_card(card);
        } else {
            self.discard.push(card);
        }

        if self.check_end() {
            self.pending_discard = 0;
        } else {
            self.begin_discard();
            self.check_end();
        }
        Ok(())
    }

    /// Move a card to the exhaust pile and tell the relics.
    pub(crate) fn exhaust_card(&mut self, card: Card) {
        self.exhaust.push(card);
        self.events.push(Event::CardExhausted { card });
        self.each_relic(|r, c| r.on_exhaust(c, &card));
    }

    fn discard_choice(&mut self, idx: usize) -> Result<(), ActionError> {
        let Phase::Discarding { count } = self.phase else {
            return Err(ActionError::WrongPhase);
        };
        if idx >= self.hand.len() {
            return Err(ActionError::BadHandIndex);
        }
        self.phase = if count <= 1 || self.hand.len() <= 1 {
            Phase::PlayerTurn
        } else {
            Phase::Discarding { count: count - 1 }
        };
        self.discard_from_hand(idx);
        self.check_end();
        Ok(())
    }

    fn begin_discard(&mut self) {
        let n = mem::take(&mut self.pending_discard);
        if n == 0 || self.hand.is_empty() {
            return;
        }
        if self.hand.len() as u32 <= n {
            // Only the cards that were in hand: triggers may draw more.
            let uids: Vec<u32> = self.hand.iter().map(|c| c.uid).collect();
            for uid in uids {
                if let Some(i) = self.hand.iter().position(|c| c.uid == uid) {
                    self.discard_from_hand(i);
                }
            }
        } else {
            self.phase = Phase::Discarding { count: n };
        }
    }

    /// Discard the card at `idx` because of a card effect. This is what
    /// triggers "if discarded" text and Spite; end-of-turn discards don't.
    fn discard_from_hand(&mut self, idx: usize) {
        let card = self.hand.remove(idx);
        self.discard.push(card);
        self.events.push(Event::CardDiscarded { card });
        for effect in card.def().on_discard {
            self.resolve_effect(effect, &[]);
        }
        let spite = self.player.statuses.get(Status::Spite);
        if spite > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Spite,
            });
            for i in self.living_enemies() {
                self.hit(Combatant::Enemy(i), spite, false);
            }
        }
    }

    /// A new card made during the fight (a token, a created copy).
    fn new_card(&mut self, id: CardId) -> Card {
        let card = Card {
            uid: self.next_uid,
            id,
            upgraded: false,
        };
        self.next_uid += 1;
        card
    }

    fn end_turn(&mut self) -> Result<(), ActionError> {
        if self.phase != Phase::PlayerTurn {
            return Err(ActionError::WrongPhase);
        }
        // Cards that bite if you are still holding them (Burn).
        let biting: Vec<Effect> = self
            .hand
            .iter()
            .flat_map(|c| c.def().end_of_turn_in_hand)
            .collect();
        for effect in biting {
            self.resolve_effect(effect, &[]);
        }
        if self.check_end() {
            return Ok(());
        }
        self.each_relic(|r, c| r.on_turn_end(c));
        self.cost_cuts.retain(|c| c.until == CostUntil::EndOfCombat);
        self.next_card_cut = 0;

        // End of turn: retained cards stay, ethereal ones are exhausted, the
        // rest are discarded. None of this triggers discard effects.
        for card in mem::take(&mut self.hand) {
            let def = card.def();
            if def.retain {
                self.hand.push(card);
            } else if def.ethereal {
                self.exhaust_card(card);
            } else {
                self.discard.push(card);
                self.events.push(Event::CardDiscarded { card });
            }
        }
        self.decay(Combatant::Player);
        let murk = self.player.statuses.get(Status::Murk);
        if murk > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Murk,
            });
            self.gain_block(Combatant::Player, murk);
        }

        self.in_enemy_phase = true;
        for i in 0..self.enemies.len() {
            if !self.enemies[i].is_alive() {
                continue;
            }
            // Stunned (just appeared): it does nothing this turn, but poison
            // still works on it.
            if self.is_stunned(i) {
                self.tick_poison(Combatant::Enemy(i));
                if self.check_end() {
                    self.in_enemy_phase = false;
                    return Ok(());
                }
                continue;
            }
            self.enemies[i].block = 0;
            self.tick_poison(Combatant::Enemy(i));
            if self.check_end() {
                self.in_enemy_phase = false;
                return Ok(());
            }
            if !self.enemies[i].is_alive() || self.is_stunned(i) {
                continue;
            }
            self.enemy_act(i);
            if self.check_end() {
                self.in_enemy_phase = false;
                return Ok(());
            }
            let ritual = self.enemies[i].statuses.get(Status::Ritual);
            if ritual > 0 {
                self.apply_status(Combatant::Enemy(i), Status::Strength, ritual);
            }
            self.decay(Combatant::Enemy(i));
            self.enemies[i].turns += 1;
            let ctx = self.ai_ctx(i);
            let e = &self.enemies[i];
            let next = e.kind.next_move(e.intent, &ctx, &mut self.rng_ai);
            self.enemies[i].intent = next;
            self.events.push(Event::EnemyIntent { enemy: i, mv: next });
        }
        self.in_enemy_phase = false;
        // The stun has been served.
        for i in 0..self.enemies.len() {
            let stun = self.enemies[i].statuses.get(Status::Stunned);
            if stun > 0 {
                self.apply_status(Combatant::Enemy(i), Status::Stunned, -stun);
            }
        }

        self.start_player_turn();
        Ok(())
    }

    // ---- turn flow ------------------------------------------------------

    fn start_player_turn(&mut self) {
        self.turn += 1;
        self.events.push(Event::TurnStarted { turn: self.turn });
        self.glove_used = false;
        self.cards_played = 0;
        let kept = self.relics.iter().map(|r| r.def().kept_block()).max();
        self.player.block = self.player.block.min(kept.unwrap_or(0));
        self.player.energy = self.energy_per_turn() + mem::take(&mut self.next_turn_energy);
        self.events.push(Event::EnergyChanged {
            energy: self.player.energy,
        });
        self.tick_poison(Combatant::Player);
        if self.check_end() {
            return;
        }
        self.each_relic(|r, c| r.on_turn_start(c));
        let miasma = self.player.statuses.get(Status::Miasma);
        if miasma > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Miasma,
            });
            let living = self.living_enemies();
            let poison = if living.is_empty() {
                miasma
            } else {
                self.poison_with_relics(miasma)
            };
            for i in living {
                self.apply_status(Combatant::Enemy(i), Status::Poison, poison);
            }
        }
        let mut draw = HAND_SIZE as i32;
        for id in self.relics.clone() {
            draw += id.def().bonus_draw(self);
        }
        // Torpor and its kin, from the turn before.
        let draw = (draw.max(0) as u32).saturating_sub(mem::take(&mut self.draw_penalty));
        self.draw_cards(draw);
        // Powers that act on the fresh hand.
        let powers: Vec<(Status, i32)> = self.player.statuses.iter().collect();
        for (status, stacks) in powers {
            status.spec().on_hand_drawn(self, stacks);
        }
        self.phase = Phase::PlayerTurn;
    }

    fn enemy_act(&mut self, i: usize) {
        let mv: EnemyMove = self.enemies[i].intent;
        self.events.push(Event::EnemyActed { enemy: i, mv });
        for action in mv.actions() {
            match action {
                MoveAction::Attack { damage, hits } => {
                    for _ in 0..hits {
                        if self.player.hp <= 0 {
                            break;
                        }
                        let d =
                            calc_attack(damage, &self.enemies[i].statuses, &self.player.statuses);
                        self.hit(Combatant::Player, d, false);
                    }
                }
                MoveAction::Block(n) => self.gain_block(Combatant::Enemy(i), n),
                MoveAction::Debuff { status, amount } => {
                    self.apply_status(Combatant::Player, status, amount)
                }
                MoveAction::Buff { status, amount } => {
                    self.apply_status(Combatant::Enemy(i), status, amount)
                }
                MoveAction::BuffAllies { status, amount } => {
                    for j in self.living_enemies() {
                        if j != i {
                            self.apply_status(Combatant::Enemy(j), status, amount);
                        }
                    }
                }
                MoveAction::AddCard { card, count } => {
                    for _ in 0..count {
                        let made = self.new_card(card);
                        self.discard.push(made);
                        self.events.push(Event::CardAdded { card: made });
                    }
                }
                MoveAction::Steal => {
                    // Your hand is already gone by now, so it takes from your
                    // draw pile (or the discard pile if that is empty).
                    if self.enemies[i].stolen.is_none() {
                        let pile = if self.draw.is_empty() {
                            &mut self.discard
                        } else {
                            &mut self.draw
                        };
                        if !pile.is_empty() {
                            let k = self.rng_ai.below(pile.len() as u32) as usize;
                            let card = pile.remove(k);
                            self.enemies[i].stolen = Some(card);
                            self.events.push(Event::CardStolen { enemy: i, card });
                        }
                    }
                }
                MoveAction::Summon(kind) => {
                    if let Some(slot) = self.free_slot() {
                        self.pending_spawns.push((slot, kind, true));
                    }
                }
            }
        }
    }

    // ---- effects --------------------------------------------------------

    fn resolve_effect(&mut self, effect: Effect, targets: &[usize]) {
        match effect {
            Effect::Damage { amount, hits } => {
                for &t in targets {
                    for _ in 0..hits {
                        if !self.enemies[t].is_alive() {
                            break;
                        }
                        let extra = self.bonus_damage;
                        let d = calc_attack(
                            amount + extra,
                            &self.player.statuses,
                            &self.enemies[t].statuses,
                        );
                        let lost = self.hit(Combatant::Enemy(t), d, false);
                        self.fangs_bite(t, lost);
                        self.reflect_thorns(t);
                        if self.player.hp <= 0 {
                            return;
                        }
                    }
                }
            }
            Effect::DamageFromStatus { status, multiplier } => {
                for &t in targets {
                    if !self.enemies[t].is_alive() {
                        continue;
                    }
                    let base = self.enemies[t].statuses.get(status) * multiplier;
                    if base <= 0 {
                        continue;
                    }
                    let extra = self.bonus_damage;
                    let d = calc_attack(
                        base + extra,
                        &self.player.statuses,
                        &self.enemies[t].statuses,
                    );
                    let lost = self.hit(Combatant::Enemy(t), d, false);
                    self.fangs_bite(t, lost);
                    self.reflect_thorns(t);
                }
            }
            Effect::DoubleStatus { status } => {
                for &t in targets {
                    let current = self.enemies[t].statuses.get(status);
                    if self.enemies[t].is_alive() && current > 0 {
                        self.apply_status(Combatant::Enemy(t), status, current);
                    }
                }
            }
            Effect::AddToHand { card, count } => {
                for _ in 0..count {
                    let made = self.new_card(card);
                    // A full hand sends the new card to the discard pile.
                    if self.hand.len() < MAX_HAND {
                        self.hand.push(made);
                    } else {
                        self.discard.push(made);
                    }
                    self.events.push(Event::CardAdded { card: made });
                }
            }
            Effect::DiscardRandom(n) => {
                for _ in 0..n {
                    if self.hand.is_empty() {
                        break;
                    }
                    let idx = self.rng_shuffle.below(self.hand.len() as u32) as usize;
                    self.discard_from_hand(idx);
                }
            }
            Effect::Block(n) => self.gain_block(Combatant::Player, n),
            Effect::Apply { status, amount } => {
                let mut amount = amount;
                if status == Status::Poison && !targets.is_empty() {
                    amount = self.poison_with_relics(amount);
                }
                for &t in targets {
                    if self.enemies[t].is_alive() {
                        self.apply_status(Combatant::Enemy(t), status, amount);
                    }
                }
            }
            Effect::ApplySelf { status, amount } => {
                self.apply_status(Combatant::Player, status, amount)
            }
            Effect::Draw(n) => self.draw_cards(n),
            Effect::EnergyNext(n) => self.next_turn_energy += n,
            Effect::CutNextCard { amount } => self.next_card_cut += amount,
            Effect::CutCostHand { amount } => {
                for uid in self.hand.iter().map(|c| c.uid).collect::<Vec<_>>() {
                    self.cut_cost(uid, amount, CostUntil::EndOfTurn);
                }
            }
            Effect::CutCostRandom { amount } => self.cut_random_in_hand(amount),
            Effect::Energy(n) => {
                self.player.energy += n;
                self.events.push(Event::EnergyChanged {
                    energy: self.player.energy,
                });
            }
            Effect::Discard(n) => self.pending_discard += n,
            Effect::TakeDamage(n) => {
                self.hit(Combatant::Player, n, false);
            }
            Effect::LoseHp(n) => {
                self.hit(Combatant::Player, n, true);
            }
            Effect::DrawLess(n) => self.draw_penalty += n,
            Effect::ExhaustHand => {
                let hand = mem::take(&mut self.hand);
                self.exhausted_by_card = hand.len() as u32;
                for card in hand {
                    self.exhaust_card(card);
                }
            }
            Effect::DrawExhausted => self.draw_cards(self.exhausted_by_card),
            Effect::EnergyExhausted => {
                self.player.energy += self.exhausted_by_card as i32;
                self.events.push(Event::EnergyChanged {
                    energy: self.player.energy,
                });
            }
        }
    }

    /// Make a random card in hand that costs something cost less until the end of the turn.
    pub(crate) fn cut_random_in_hand(&mut self, amount: i32) {
        let worth_cutting: Vec<u32> = self
            .hand
            .iter()
            .filter(|c| !c.def().unplayable && self.cost_of(c) > 0)
            .map(|c| c.uid)
            .collect();
        if !worth_cutting.is_empty() {
            let at = self.rng_shuffle.below(worth_cutting.len() as u32) as usize;
            self.cut_cost(worth_cutting[at], amount, CostUntil::EndOfTurn);
        }
    }

    pub(crate) fn draw_cards(&mut self, n: u32) {
        for _ in 0..n {
            if self.hand.len() >= MAX_HAND {
                break;
            }
            if self.draw.is_empty() {
                if self.discard.is_empty() {
                    break;
                }
                self.draw = mem::take(&mut self.discard);
                self.rng_shuffle.shuffle(&mut self.draw);
                self.events.push(Event::Shuffled);
                self.each_relic(|r, c| r.on_shuffle(c));
            }
            let card = self.draw.pop().expect("draw pile refilled above");
            self.hand.push(card);
            self.events.push(Event::CardDrawn { card });
        }
    }

    // ---- primitives -----------------------------------------------------

    fn parts(&mut self, who: Combatant) -> (&mut i32, &mut i32, &mut Statuses) {
        match who {
            Combatant::Player => {
                let p = &mut self.player;
                (&mut p.hp, &mut p.block, &mut p.statuses)
            }
            Combatant::Enemy(i) => {
                let e = &mut self.enemies[i];
                (&mut e.hp, &mut e.block, &mut e.statuses)
            }
        }
    }

    fn statuses(&self, who: Combatant) -> &Statuses {
        match who {
            Combatant::Player => &self.player.statuses,
            Combatant::Enemy(i) => &self.enemies[i].statuses,
        }
    }

    /// Deal `amount` damage. Unblockable damage (poison) skips block.
    /// Returns the HP actually lost.
    pub(crate) fn hit(&mut self, target: Combatant, amount: i32, unblockable: bool) -> i32 {
        let (hp, block, _) = self.parts(target);
        let blocked = if unblockable { 0 } else { amount.min(*block) };
        *block -= blocked;
        let hp_loss = (amount - blocked).min(*hp);
        *hp -= hp_loss;
        let hp_left = *hp;
        self.events.push(Event::Damage {
            target,
            amount,
            blocked,
            hp_loss,
            hp_left,
        });
        if let Combatant::Enemy(enemy) = target {
            if hp_left == 0 {
                self.events.push(Event::EnemyDied { enemy });
                self.kills += 1;
                self.on_enemy_died(enemy);
            } else {
                self.update_phase(enemy);
            }
        }
        hp_loss
    }

    /// Fangs: a hit of yours that got past Block poisons what it hit.
    fn fangs_bite(&mut self, enemy: usize, hp_lost: i32) {
        let fangs = self.player.statuses.get(Status::Fangs);
        if fangs > 0 && hp_lost > 0 && self.enemies[enemy].is_alive() {
            self.events.push(Event::PowerTriggered {
                status: Status::Fangs,
            });
            let poison = self.poison_with_relics(fangs);
            self.apply_status(Combatant::Enemy(enemy), Status::Poison, poison);
        }
    }

    /// How much Poison you really apply, once relics like Adder Fang have had their say.
    /// For anything you do: cards, and powers like Miasma and Fangs alike.
    fn poison_with_relics(&mut self, amount: i32) -> i32 {
        let mut amount = amount;
        for id in self.relics.clone() {
            amount = id.def().on_apply_poison(self, amount);
        }
        amount
    }

    /// Everything that happens when an enemy dies.
    fn on_enemy_died(&mut self, dead: usize) {
        // A stolen card goes back to its owner.
        if let Some(card) = self.enemies[dead].stolen.take() {
            self.discard.push(card);
            self.events.push(Event::CardReturned { card });
        }
        self.each_relic(|r, c| r.on_enemy_death(c, dead));
        let spec = self.enemies[dead].kind.spec();
        spec.on_death(self, dead);
    }

    /// Whatever an enemy does when it is hurt and lives on (a boss growing stronger).
    fn update_phase(&mut self, i: usize) {
        let spec = self.enemies[i].kind.spec();
        spec.on_hurt(self, i);
    }

    /// Thorns: attacking this enemy hurts you (your Block soaks it up).
    fn reflect_thorns(&mut self, t: usize) {
        let thorns = self.enemies[t].statuses.get(Status::Thorns);
        if thorns > 0 && self.player.hp > 0 {
            self.hit(Combatant::Player, thorns, false);
        }
    }

    fn ai_ctx(&self, i: usize) -> AiCtx {
        let e = &self.enemies[i];
        AiCtx {
            turns: e.turns,
            hp: e.hp,
            max_hp: e.max_hp,
            holding: e.stolen.is_some(),
            free_slots: self.free_slots(),
        }
    }

    /// Dead slots nothing is already about to fill.
    fn free_slots(&self) -> usize {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(i, e)| !e.is_alive() && !self.pending_spawns.iter().any(|(s, ..)| s == i))
            .count()
    }

    /// A free place for an extra spawn: an empty slot, else a new one if the
    /// field is not yet full.
    pub(crate) fn extra_slot(&self) -> Option<usize> {
        if let Some(i) = self.free_slot() {
            return Some(i);
        }
        let len = self.enemies.len();
        let appended = self
            .pending_spawns
            .iter()
            .filter(|(s, ..)| *s >= len)
            .count();
        (len + appended < MAX_ENEMIES).then_some(len + appended)
    }

    fn is_stunned(&self, i: usize) -> bool {
        self.enemies[i].statuses.get(Status::Stunned) > 0
    }

    fn free_slot(&self) -> Option<usize> {
        (0..self.enemies.len()).find(|i| {
            !self.enemies[*i].is_alive() && !self.pending_spawns.iter().any(|(s, ..)| s == i)
        })
    }

    /// Bring the waiting spawns into their slots.
    fn flush_spawns(&mut self) {
        for (slot, kind, minion) in mem::take(&mut self.pending_spawns) {
            if slot < self.enemies.len() && self.enemies[slot].is_alive() {
                continue;
            }
            let (lo, hi) = kind.hp_range();
            let hp = self.rng_ai.range(lo, hi);
            let enemy = Enemy {
                kind,
                hp,
                max_hp: hp,
                block: 0,
                statuses: Statuses::default(),
                intent: kind.first_move(&mut self.rng_ai),
                turns: 0,
                stolen: None,
                phase: 1,
                minion,
            };
            if slot < self.enemies.len() {
                self.enemies[slot] = enemy;
            } else {
                // A new place on the field, past the last one.
                self.enemies.push(enemy);
            }
            self.events.push(Event::EnemySpawned { enemy: slot, kind });
            let intent = self.enemies[slot].intent;
            self.events.push(Event::EnemyIntent {
                enemy: slot,
                mv: intent,
            });
            // Whatever just appeared sits out its first turn.
            self.apply_status(Combatant::Enemy(slot), Status::Stunned, 1);
        }
    }

    pub(crate) fn gain_block(&mut self, who: Combatant, base: i32) {
        let amount = calc_block(base, self.statuses(who));
        let (_, block, _) = self.parts(who);
        *block += amount;
        self.events.push(Event::BlockGained { who, amount });
    }

    pub(crate) fn apply_status(&mut self, who: Combatant, status: Status, delta: i32) {
        let (_, _, statuses) = self.parts(who);
        let total = statuses.add(status, delta);
        self.events.push(Event::StatusChanged {
            who,
            status,
            delta,
            total,
        });
    }

    fn tick_poison(&mut self, who: Combatant) {
        let poison = self.statuses(who).get(Status::Poison);
        if poison > 0 {
            self.hit(who, poison, true);
            self.apply_status(who, Status::Poison, -1);
        }
    }

    /// Duration statuses lose a stack at the end of their owner's turn.
    fn decay(&mut self, who: Combatant) {
        for status in [Status::Weak, Status::Vulnerable, Status::Frail] {
            if self.statuses(who).get(status) > 0 {
                self.apply_status(who, status, -1);
            }
        }
    }

    /// With the last of the non-minions gone, the minions run away. Returns
    /// true if any did (the fight is won).
    fn minions_flee(&mut self) -> bool {
        if self.enemies.iter().any(|e| e.is_alive() && !e.minion) {
            return false;
        }
        let fleeing = self.living_enemies();
        for &i in &fleeing {
            self.enemies[i].hp = 0;
            if let Some(card) = self.enemies[i].stolen.take() {
                self.discard.push(card);
                self.events.push(Event::CardReturned { card });
            }
            self.events.push(Event::EnemyFled { enemy: i });
        }
        !fleeing.is_empty()
    }

    /// Settle win/loss. Returns true if combat is over.
    fn check_end(&mut self) -> bool {
        self.flush_spawns();
        if self.is_over() {
            return true;
        }
        if self.player.hp <= 0 {
            self.phase = Phase::Lost;
            self.events.push(Event::Defeat);
            true
        } else if self.enemies.iter().all(|e| !e.is_alive()) || self.minions_flee() {
            self.phase = Phase::Won;
            self.events.push(Event::Victory);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::haunter_starter_deck;
    use crate::encounter::EncounterId;
    use crate::relic::stillwater_pearl::KEPT_BLOCK;

    fn seed() -> Seed {
        "K7QM-X2PA".parse().unwrap()
    }

    fn fight(enemies: &[EnemyKind]) -> Combat {
        Combat::new(seed(), 0, &haunter_starter_deck(), 80, 80, enemies)
    }

    /// Replace the hand with exactly these cards.
    fn set_hand(c: &mut Combat, cards: &[CardId]) {
        c.hand = cards
            .iter()
            .enumerate()
            .map(|(i, &id)| Card {
                uid: 1000 + i as u32,
                id,
                upgraded: false,
            })
            .collect();
    }

    fn play(c: &mut Combat, hand_index: usize, target: Option<usize>) -> Vec<Event> {
        c.apply(Action::PlayCard { hand_index, target }).unwrap()
    }

    const LEECH: EnemyKind = EnemyKind::MireLeech;

    #[test]
    fn opening_state() {
        let mut c = fight(&[LEECH, LEECH]);
        assert_eq!(c.hand.len(), 5);
        assert_eq!(c.draw.len(), 7);
        assert_eq!(c.player.energy, 3);
        assert_eq!(c.turn, 1);
        assert_eq!(c.phase, Phase::PlayerTurn);
        let events = c.take_events();
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::CardDrawn { .. }))
                .count(),
            5
        );
    }

    #[test]
    fn same_seed_same_fight() {
        let a = fight(&[LEECH, EnemyKind::RotHound]);
        let b = fight(&[LEECH, EnemyKind::RotHound]);
        assert_eq!(a.hand, b.hand);
        assert_eq!(a.draw, b.draw);
        assert_eq!(a.enemies[0].hp, b.enemies[0].hp);
        assert_eq!(a.enemies[1].intent, b.enemies[1].intent);
    }

    #[test]
    fn different_fight_index_differs() {
        let a = Combat::new(seed(), 0, &haunter_starter_deck(), 80, 80, &[LEECH]);
        let b = Combat::new(seed(), 1, &haunter_starter_deck(), 80, 80, &[LEECH]);
        assert_ne!(a.hand, b.hand);
    }

    #[test]
    fn cut_deals_damage_and_spends_energy() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Cut]);
        let hp = c.enemies[0].hp;
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, hp - 6);
        assert_eq!(c.player.energy, 2);
        assert!(c.hand.is_empty());
        assert_eq!(c.discard.len(), 1);
    }

    #[test]
    fn block_absorbs_damage() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::LeechBite; // 5 damage
        set_hand(&mut c, &[CardId::Shroud]);
        play(&mut c, 0, None);
        assert_eq!(c.player.block, 5);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, 80);
    }

    #[test]
    fn partial_block_lets_rest_through() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::LeechBite;
        c.player.block = 2;
        c.apply(Action::EndTurn).unwrap();
        // Block clears at the start of the player's turn, after the attack.
        assert_eq!(c.player.hp, 77);
    }

    #[test]
    fn weak_reduces_and_vulnerable_increases_damage() {
        let mut weak = Statuses::default();
        weak.add(Status::Weak, 1);
        let mut vuln = Statuses::default();
        vuln.add(Status::Vulnerable, 1);
        let none = Statuses::default();
        assert_eq!(calc_attack(6, &weak, &none), 4);
        assert_eq!(calc_attack(6, &none, &vuln), 9);
        assert_eq!(calc_attack(6, &weak, &vuln), 6);
        let mut strong = Statuses::default();
        strong.add(Status::Strength, 2);
        assert_eq!(calc_attack(6, &strong, &none), 8);
        let mut feeble = Statuses::default();
        feeble.add(Status::Strength, -10);
        assert_eq!(calc_attack(6, &feeble, &none), 0);
    }

    #[test]
    fn frail_and_dexterity_change_block() {
        let mut s = Statuses::default();
        s.add(Status::Dexterity, 2);
        assert_eq!(calc_block(5, &s), 7);
        s.add(Status::Frail, 1);
        assert_eq!(calc_block(5, &s), 5);
    }

    #[test]
    fn sting_is_free_and_applies_weak() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Sting]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.player.energy, 3);
        assert_eq!(c.enemies[0].statuses.get(Status::Weak), 1);
    }

    #[test]
    fn weak_enemy_hits_softer_then_decays() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::LeechBite;
        set_hand(&mut c, &[CardId::Sting]);
        play(&mut c, 0, Some(0));
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, 80 - 3); // 5 * 0.75 = 3
        assert_eq!(c.enemies[0].statuses.get(Status::Weak), 0);
    }

    #[test]
    fn poison_ticks_then_shrinks() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].hp = 30;
        c.enemies[0].max_hp = 30;
        set_hand(&mut c, &[CardId::VenomKiss]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].statuses.get(Status::Poison), 5);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].hp, 25);
        assert_eq!(c.enemies[0].statuses.get(Status::Poison), 4);
    }

    #[test]
    fn poison_ignores_block() {
        let mut c = fight(&[EnemyKind::BogWisp]);
        c.enemies[0].hp = 30;
        c.enemies[0].block = 99;
        c.enemies[0].statuses.add(Status::Poison, 3);
        // The wisp's block resets at the start of its turn, then poison hits.
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].hp, 27);
    }

    #[test]
    fn poison_can_win_the_fight() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].hp = 3;
        c.enemies[0].statuses.add(Status::Poison, 3);
        let events = c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.phase, Phase::Won);
        assert!(events.contains(&Event::EnemyDied { enemy: 0 }));
        assert_eq!(events.last(), Some(&Event::Victory));
    }

    #[test]
    fn multi_hit_stops_when_target_dies() {
        let mut c = fight(&[LEECH, LEECH]);
        c.enemies[0].hp = 4;
        set_hand(&mut c, &[CardId::Flurry]);
        let events = play(&mut c, 0, Some(0));
        let hits = events
            .iter()
            .filter(|e| matches!(e, Event::Damage { .. }))
            .count();
        assert_eq!(hits, 2); // 3 damage, then the killing blow; no third
        assert!(!c.enemies[0].is_alive());
        assert!(c.enemies[1].is_alive());
        assert_ne!(c.phase, Phase::Won);
    }

    #[test]
    fn gale_hits_every_living_enemy() {
        let mut c = fight(&[LEECH, LEECH, LEECH]);
        c.enemies[1].hp = 0; // already dead
        let hp0 = c.enemies[0].hp;
        let hp2 = c.enemies[2].hp;
        set_hand(&mut c, &[CardId::Gale]);
        let events = play(&mut c, 0, None);
        assert_eq!(c.enemies[0].hp, hp0 - 4);
        assert_eq!(c.enemies[2].hp, hp2 - 4);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::Damage { .. }))
                .count(),
            2
        );
    }

    #[test]
    fn fade_makes_the_player_discard() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Fade, CardId::Cut, CardId::Shroud]);
        play(&mut c, 0, None);
        assert_eq!(c.player.block, 7);
        assert_eq!(c.phase, Phase::Discarding { count: 1 });
        // Other actions are refused while a discard is pending.
        assert_eq!(c.apply(Action::EndTurn), Err(ActionError::WrongPhase));
        assert_eq!(
            c.apply(Action::PlayCard {
                hand_index: 0,
                target: Some(0)
            }),
            Err(ActionError::WrongPhase)
        );
        let events = c.apply(Action::Discard { hand_index: 1 }).unwrap();
        assert_eq!(c.phase, Phase::PlayerTurn);
        assert_eq!(c.hand.len(), 1);
        assert!(matches!(events[0], Event::CardDiscarded { card } if card.id == CardId::Shroud));
    }

    #[test]
    fn fade_with_empty_hand_just_gives_block() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Fade]);
        play(&mut c, 0, None);
        assert_eq!(c.phase, Phase::PlayerTurn);
    }

    #[test]
    fn fade_with_one_other_card_discards_it_automatically() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Fade, CardId::Cut]);
        play(&mut c, 0, None);
        assert_eq!(c.phase, Phase::PlayerTurn);
        assert!(c.hand.is_empty());
    }

    #[test]
    fn exhausted_cards_leave_the_game() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Siphon]);
        let before_draw = c.draw.len();
        let events = play(&mut c, 0, None);
        assert_eq!(c.hand.len(), 2);
        assert_eq!(c.draw.len(), before_draw - 2);
        assert_eq!(c.exhaust.len(), 1);
        assert!(c.discard.is_empty());
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::CardExhausted { .. }))
        );
    }

    #[test]
    fn errors_leave_state_untouched() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Cut]);
        c.player.energy = 0;
        assert_eq!(
            c.apply(Action::PlayCard {
                hand_index: 0,
                target: Some(0)
            }),
            Err(ActionError::NotEnoughEnergy)
        );
        c.player.energy = 3;
        assert_eq!(
            c.apply(Action::PlayCard {
                hand_index: 0,
                target: None
            }),
            Err(ActionError::NeedsTarget)
        );
        assert_eq!(
            c.apply(Action::PlayCard {
                hand_index: 0,
                target: Some(7)
            }),
            Err(ActionError::BadTarget)
        );
        assert_eq!(
            c.apply(Action::PlayCard {
                hand_index: 9,
                target: Some(0)
            }),
            Err(ActionError::BadHandIndex)
        );
        assert_eq!(c.hand.len(), 1);
        assert_eq!(c.player.energy, 3);
    }

    #[test]
    fn cannot_target_a_dead_enemy() {
        let mut c = fight(&[LEECH, LEECH]);
        c.enemies[0].hp = 0;
        set_hand(&mut c, &[CardId::Cut]);
        assert_eq!(
            c.apply(Action::PlayCard {
                hand_index: 0,
                target: Some(0)
            }),
            Err(ActionError::BadTarget)
        );
    }

    #[test]
    fn end_turn_cycles_hand_energy_and_block() {
        let mut c = fight(&[LEECH]);
        c.player.energy = 0;
        c.player.block = 9;
        let events = c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.turn, 2);
        assert_eq!(c.hand.len(), 5);
        assert_eq!(c.player.energy, 3);
        assert_eq!(c.player.block, 0);
        assert!(events.contains(&Event::TurnStarted { turn: 2 }));
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::EnemyActed { enemy: 0, .. }))
        );
    }

    #[test]
    fn enemy_picks_a_new_intent_each_turn() {
        let mut c = fight(&[LEECH]);
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::EnemyIntent { enemy: 0, .. }))
        );
    }

    #[test]
    fn discard_pile_reshuffles_when_draw_runs_out() {
        let mut c = fight(&[LEECH]);
        c.draw.truncate(2);
        let total = c.hand.len() + c.draw.len() + c.discard.len();
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(events.contains(&Event::Shuffled));
        assert_eq!(c.hand.len(), 5);
        assert_eq!(c.hand.len() + c.draw.len() + c.discard.len(), total);
    }

    #[test]
    fn drawing_with_nothing_left_is_fine() {
        let mut c = fight(&[LEECH]);
        c.draw.clear();
        c.discard.clear();
        set_hand(&mut c, &[CardId::Siphon]);
        play(&mut c, 0, None);
        assert!(c.hand.is_empty());
    }

    #[test]
    fn hand_is_capped() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Siphon; 10]);
        play(&mut c, 0, None);
        assert_eq!(c.hand.len(), MAX_HAND);
    }

    #[test]
    fn victory_ends_the_fight() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].hp = 1;
        set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
        let events = play(&mut c, 0, Some(0));
        assert_eq!(events.last(), Some(&Event::Victory));
        assert_eq!(c.phase, Phase::Won);
        assert_eq!(c.apply(Action::EndTurn), Err(ActionError::WrongPhase));
        assert_eq!(
            c.apply(Action::PlayCard {
                hand_index: 0,
                target: Some(0)
            }),
            Err(ActionError::WrongPhase)
        );
    }

    #[test]
    fn defeat_when_player_hp_hits_zero() {
        let mut c = fight(&[EnemyKind::RotHound]);
        c.player.hp = 4;
        c.enemies[0].intent = EnemyMove::HoundLunge; // 3 x 2
        let events = c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.phase, Phase::Lost);
        assert_eq!(c.player.hp, 0);
        assert_eq!(events.last(), Some(&Event::Defeat));
    }

    #[test]
    fn howl_buffs_the_hound_and_weakens_the_player() {
        let mut c = fight(&[EnemyKind::RotHound]);
        c.enemies[0].intent = EnemyMove::HoundHowl;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].statuses.get(Status::Strength), 1);
        // Vulnerable applied during the enemy turn lasts through the player's.
        assert_eq!(c.player.statuses.get(Status::Vulnerable), 1);
    }

    #[test]
    fn wisp_block_protects_it_through_the_players_turn() {
        let mut c = fight(&[EnemyKind::BogWisp]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].block, 6);
        let hp = c.enemies[0].hp;
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, hp); // 6 damage fully blocked
        assert_eq!(c.enemies[0].block, 0);
    }

    #[test]
    fn intent_reflects_current_statuses() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::LeechBite;
        assert_eq!(c.intent(0).attack, Some((5, 1)));
        c.player.statuses.add(Status::Vulnerable, 1);
        assert_eq!(c.intent(0).attack, Some((7, 1)));
        c.enemies[0].intent = EnemyMove::LeechLatch;
        assert!(c.intent(0).debuff);
    }

    #[test]
    fn full_scripted_fight_is_reproducible() {
        // A trivial policy: play every affordable card at the first living
        // enemy, then end turn. Two runs must produce identical event logs.
        fn run() -> (Vec<Event>, Phase) {
            let mut c = fight(&[LEECH, EnemyKind::BogWisp]);
            let mut log = c.take_events();
            for _ in 0..60 {
                if c.is_over() {
                    break;
                }
                let mut acted = false;
                if c.phase == Phase::PlayerTurn {
                    for i in 0..c.hand.len() {
                        if c.can_play(i) {
                            let t = c.living_enemies().first().copied();
                            log.extend(
                                c.apply(Action::PlayCard {
                                    hand_index: i,
                                    target: t,
                                })
                                .unwrap(),
                            );
                            acted = true;
                            break;
                        }
                    }
                }
                if !acted {
                    let a = match c.phase {
                        Phase::Discarding { .. } => Action::Discard { hand_index: 0 },
                        _ => Action::EndTurn,
                    };
                    log.extend(c.apply(a).unwrap());
                }
            }
            (log, c.phase)
        }
        let (a, pa) = run();
        let (b, pb) = run();
        assert_eq!(a, b);
        assert_eq!(pa, pb);
        assert!(
            matches!(pa, Phase::Won | Phase::Lost),
            "fight should finish"
        );
    }

    // ---- new cards, keywords and powers ----------------------------------

    fn poison_of(c: &Combat, i: usize) -> i32 {
        c.enemies[i].statuses.get(Status::Poison)
    }

    fn count_events(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    #[test]
    fn curdle_doubles_poison_and_does_nothing_without_any() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].statuses.add(Status::Poison, 5);
        set_hand(&mut c, &[CardId::Curdle]);
        play(&mut c, 0, Some(0));
        assert_eq!(poison_of(&c, 0), 10);
        assert_eq!(c.exhaust.len(), 1);

        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Curdle]);
        let events = play(&mut c, 0, Some(0));
        assert_eq!(poison_of(&c, 0), 0);
        assert_eq!(
            count_events(&events, |e| matches!(e, Event::StatusChanged { .. })),
            0
        );
    }

    #[test]
    fn wither_hits_for_twice_the_poison_and_respects_vulnerable() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].hp = 60;
        c.enemies[0].statuses.add(Status::Poison, 6);
        set_hand(&mut c, &[CardId::Wither]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, 48);

        let mut c = fight(&[LEECH]);
        c.enemies[0].hp = 60;
        c.enemies[0].statuses.add(Status::Poison, 6);
        c.enemies[0].statuses.add(Status::Vulnerable, 1);
        set_hand(&mut c, &[CardId::Wither]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, 42, "12 * 1.5 = 18");
    }

    #[test]
    fn wither_with_no_poison_deals_nothing() {
        let mut c = fight(&[LEECH]);
        let hp = c.enemies[0].hp;
        set_hand(&mut c, &[CardId::Wither]);
        let events = play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, hp);
        assert_eq!(
            count_events(&events, |e| matches!(e, Event::Damage { .. })),
            0
        );
    }

    #[test]
    fn wither_preview_matches_the_real_hit() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].hp = 99;
        c.enemies[0].statuses.add(Status::Poison, 4);
        c.player.statuses.add(Status::Strength, 1);
        let def = CardId::Wither.def();
        let (shown, _, _) = def
            .damage_preview(&c.player.statuses, &c.enemies[0].statuses)
            .unwrap();
        set_hand(&mut c, &[CardId::Wither]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, 99 - shown);
    }

    #[test]
    fn plague_cloud_poisons_every_living_enemy() {
        let mut c = fight(&[LEECH, LEECH, LEECH]);
        c.enemies[1].hp = 0;
        set_hand(&mut c, &[CardId::PlagueCloud]);
        play(&mut c, 0, None);
        assert_eq!(poison_of(&c, 0), 3);
        assert_eq!(poison_of(&c, 1), 0, "the dead are left alone");
        assert_eq!(poison_of(&c, 2), 3);
    }

    #[test]
    fn creeping_rot_and_festering_cut_combine_effects() {
        let mut c = fight(&[LEECH]);
        let hp = c.enemies[0].hp;
        set_hand(&mut c, &[CardId::CreepingRot, CardId::FesteringCut]);
        play(&mut c, 0, Some(0));
        assert_eq!(poison_of(&c, 0), 4);
        assert_eq!(c.enemies[0].statuses.get(Status::Weak), 1);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, hp - 4);
        assert_eq!(poison_of(&c, 0), 7);
    }

    #[test]
    fn sliver_storm_creates_three_playable_slivers() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::SliverStorm]);
        let events = play(&mut c, 0, None);
        assert_eq!(c.hand.len(), 3);
        assert!(c.hand.iter().all(|x| x.id == CardId::Sliver));
        assert_eq!(
            count_events(&events, |e| matches!(e, Event::CardAdded { .. })),
            3
        );
        assert_eq!(c.exhaust.len(), 1, "the storm itself exhausts");
        // Created cards have unique ids that don't clash with the deck's.
        let mut uids: Vec<u32> = c.hand.iter().map(|x| x.uid).collect();
        uids.extend(c.draw.iter().map(|x| x.uid));
        uids.extend(c.exhaust.iter().map(|x| x.uid));
        uids.sort();
        let n = uids.len();
        uids.dedup();
        assert_eq!(uids.len(), n);

        // They are free, hit for 4 and exhaust.
        let hp = c.enemies[0].hp;
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, hp - 4);
        assert_eq!(c.player.energy, 2, "storm cost 1, sliver cost 0");
        assert_eq!(c.exhaust.len(), 2);
    }

    #[test]
    fn created_cards_go_to_the_discard_pile_when_the_hand_is_full() {
        let mut c = fight(&[LEECH]);
        let mut hand = vec![CardId::SliverStorm];
        hand.extend([CardId::Cut; 9]);
        set_hand(&mut c, &hand);
        play(&mut c, 0, None);
        assert_eq!(c.hand.len(), MAX_HAND);
        assert_eq!(c.hand.iter().filter(|x| x.id == CardId::Sliver).count(), 1);
        assert_eq!(
            c.discard.iter().filter(|x| x.id == CardId::Sliver).count(),
            2
        );
    }

    #[test]
    fn small_attacks_hit_the_right_number_of_times() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Skitter]);
        let events = play(&mut c, 0, Some(0));
        assert_eq!(
            count_events(&events, |e| matches!(e, Event::Damage { .. })),
            2
        );

        let mut c = fight(&[LEECH, LEECH]);
        set_hand(&mut c, &[CardId::NeedleStorm]);
        let events = play(&mut c, 0, None);
        assert_eq!(
            count_events(&events, |e| matches!(e, Event::Damage { .. })),
            4
        );
    }

    #[test]
    fn shuffle_step_draws_then_asks_for_a_discard() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::ShuffleStep, CardId::Cut]);
        play(&mut c, 0, None);
        assert_eq!(c.hand.len(), 3);
        assert_eq!(c.phase, Phase::Discarding { count: 1 });
        assert_eq!(c.player.energy, 3, "it was free");
    }

    #[test]
    fn a_discarded_lullaby_pays_out_energy() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Fade, CardId::LostLullaby, CardId::Cut]);
        play(&mut c, 0, None); // Fade costs 1
        assert_eq!(c.player.energy, 2);
        assert_eq!(c.phase, Phase::Discarding { count: 1 });
        c.apply(Action::Discard { hand_index: 0 }).unwrap(); // the Lullaby
        assert_eq!(c.player.energy, 3, "+1 from being discarded");
        assert_eq!(c.player.block, 7, "but its block never happens");
    }

    #[test]
    fn a_discarded_deep_sleep_draws_two() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Fade, CardId::DeepSleep]);
        c.draw = (0..6)
            .map(|i| Card {
                uid: 700 + i,
                id: CardId::Cut,
                upgraded: false,
            })
            .collect();
        play(&mut c, 0, None); // only card left is discarded automatically
        assert_eq!(c.hand.len(), 2);
        assert_eq!(c.discard.len(), 2, "Fade and Deep Sleep");
    }

    #[test]
    fn end_of_turn_discards_trigger_nothing() {
        let mut c = fight(&[LEECH]);
        c.player.statuses.add(Status::Spite, 5);
        set_hand(&mut c, &[CardId::LostLullaby, CardId::DeepSleep]);
        let hp = c.enemies[0].hp;
        c.take_events();
        let events = c.apply(Action::EndTurn).unwrap();
        // Energy is reset once for the new turn and nothing else changes it.
        assert_eq!(
            count_events(&events, |e| matches!(e, Event::EnergyChanged { .. })),
            1
        );
        assert_eq!(
            count_events(&events, |e| matches!(e, Event::PowerTriggered { .. })),
            0
        );
        assert_eq!(c.enemies[0].hp, hp);
    }

    #[test]
    fn reckless_dash_discards_random_cards_deterministically() {
        let run = || {
            let mut c = fight(&[LEECH]);
            set_hand(&mut c, &[CardId::RecklessDash, CardId::Cut, CardId::Shroud]);
            play(&mut c, 0, None);
            (c.hand.clone(), c.discard.clone())
        };
        let (hand, discard) = run();
        assert_eq!(run(), (hand.clone(), discard.clone()));
        // 2 other cards + 3 drawn - 2 discarded = 3 in hand.
        assert_eq!(hand.len(), 3);
        assert_eq!(discard.len(), 3, "the dash and the two discarded cards");
    }

    #[test]
    fn random_discards_trigger_discard_effects() {
        for n in 0..20 {
            let mut c = Combat::new(
                Seed::from_bits(n),
                0,
                &haunter_starter_deck(),
                80,
                80,
                &[LEECH],
            );
            c.draw = (0..3)
                .map(|i| Card {
                    uid: 800 + i,
                    id: CardId::Cut,
                    upgraded: false,
                })
                .collect();
            set_hand(&mut c, &[CardId::RecklessDash, CardId::LostLullaby]);
            play(&mut c, 0, None);
            let lullaby_gone = c.discard.iter().any(|x| x.id == CardId::LostLullaby);
            assert_eq!(
                c.player.energy,
                if lullaby_gone { 4 } else { 3 },
                "seed {n}"
            );
        }
    }

    #[test]
    fn reckless_dash_with_a_small_hand_discards_what_it_can() {
        let mut c = fight(&[LEECH]);
        c.draw.clear();
        c.discard.clear();
        set_hand(&mut c, &[CardId::RecklessDash, CardId::Cut]);
        play(&mut c, 0, None);
        assert!(c.hand.is_empty());
        assert_eq!(c.discard.len(), 2);
    }

    #[test]
    fn grudge_punishes_every_discard_and_leaves_play_for_good() {
        let mut c = fight(&[LEECH, LEECH]);
        set_hand(
            &mut c,
            &[CardId::Grudge, CardId::Fade, CardId::Cut, CardId::Cut],
        );
        play(&mut c, 0, None);
        assert_eq!(c.in_play.len(), 1);
        assert!(
            c.discard.is_empty() && c.exhaust.is_empty(),
            "powers use no pile"
        );
        let hp: Vec<i32> = c.enemies.iter().map(|e| e.hp).collect();
        play(&mut c, 0, None); // Fade
        c.apply(Action::Discard { hand_index: 0 }).unwrap();
        for (i, e) in c.enemies.iter().enumerate() {
            assert_eq!(e.hp, hp[i] - 3, "enemy {i}");
        }
    }

    #[test]
    fn grudge_can_win_the_fight() {
        let mut c = fight(&[LEECH]);
        c.player.statuses.add(Status::Spite, 3);
        c.enemies[0].hp = 3;
        set_hand(&mut c, &[CardId::Fade, CardId::Cut, CardId::Cut]);
        play(&mut c, 0, None);
        let events = c.apply(Action::Discard { hand_index: 0 }).unwrap();
        assert_eq!(c.phase, Phase::Won);
        assert_eq!(events.last(), Some(&Event::Victory));
    }

    #[test]
    fn miasma_poisons_everyone_at_the_start_of_each_turn() {
        let mut c = fight(&[LEECH, LEECH]);
        c.enemies[0].hp = 50;
        c.enemies[1].hp = 50;
        set_hand(&mut c, &[CardId::Miasma]);
        play(&mut c, 0, None);
        assert_eq!(poison_of(&c, 0), 0, "it works from next turn");
        c.apply(Action::EndTurn).unwrap();
        assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (1, 1));
        assert_eq!(c.enemies[0].hp, 50);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].hp, 49, "one tick of poison");
        assert_eq!(poison_of(&c, 0), 1, "ticked down, then Miasma added one");
        c.apply(Action::EndTurn).unwrap();
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].hp, 47, "powers last the whole fight");
    }

    #[test]
    fn adder_fang_adds_one_to_poison_from_powers_too() {
        // Miasma: 1 a turn becomes 2 on each enemy, however many there are.
        let mut c = fight(&[LEECH, LEECH]);
        c.relics.push(RelicId::AdderFang);
        c.player.statuses.add(Status::Miasma, 1);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (2, 2));

        // Fangs: each hit that gets through.
        let mut c = fight(&[LEECH]);
        c.relics.push(RelicId::AdderFang);
        c.player.statuses.add(Status::Fangs, 1);
        c.enemies[0].hp = 99;
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        assert_eq!(poison_of(&c, 0), 2);

        // Without the relic, as before.
        let mut c = fight(&[LEECH]);
        c.player.statuses.add(Status::Miasma, 1);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(poison_of(&c, 0), 1);
    }

    #[test]
    fn miasma_stacks() {
        let mut c = fight(&[LEECH]);
        c.player.energy = 9;
        set_hand(&mut c, &[CardId::Miasma, CardId::Miasma]);
        play(&mut c, 0, None);
        play(&mut c, 0, None);
        assert_eq!(c.player.statuses.get(Status::Miasma), 2);
        assert_eq!(c.in_play.len(), 2);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(poison_of(&c, 0), 2);
    }

    #[test]
    fn dusk_cloak_blocks_before_the_enemies_act() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::LeechBite; // 5 damage
        set_hand(&mut c, &[CardId::DuskCloak]);
        play(&mut c, 0, None);
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(events.contains(&Event::PowerTriggered {
            status: Status::Murk
        }));
        assert_eq!(c.player.hp, 80 - 2, "3 of the 5 damage was blocked");
    }

    #[test]
    fn fangs_poison_what_your_hits_get_past_block_to_hurt() {
        let mut c = fight(&[LEECH, LEECH]);
        c.player.energy = 9;
        set_hand(
            &mut c,
            &[CardId::Fangs, CardId::Cut, CardId::Shroud, CardId::Gale],
        );
        play(&mut c, 0, None); // Fangs
        play(&mut c, 0, Some(1)); // Cut on enemy 1
        assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (0, 1));
        play(&mut c, 0, None); // Shroud: not an attack
        assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (0, 1));
        play(&mut c, 0, None); // Gale hits both
        assert_eq!((poison_of(&c, 0), poison_of(&c, 1)), (1, 2));
    }

    #[test]
    fn fangs_do_nothing_when_block_soaks_up_the_hit() {
        let mut c = fight(&[LEECH]);
        c.player.statuses.add(Status::Fangs, 1);
        c.enemies[0].hp = 99;
        c.enemies[0].block = 10;
        set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
        play(&mut c, 0, Some(0)); // 6 into 10 Block
        assert_eq!(poison_of(&c, 0), 0);
        assert_eq!(c.enemies[0].block, 4);
        play(&mut c, 0, Some(0)); // 6 into 4 Block: 2 gets through
        assert_eq!(poison_of(&c, 0), 1);
    }

    #[test]
    fn fangs_poison_every_hit_of_a_multi_hit_attack() {
        let mut c = fight(&[LEECH]);
        c.player.statuses.add(Status::Fangs, 1);
        c.enemies[0].hp = 99;
        set_hand(&mut c, &[CardId::Flurry]);
        play(&mut c, 0, Some(0));
        assert_eq!(poison_of(&c, 0), 3, "three hits, one Poison each");
        // But only the hits that got through.
        let mut c = fight(&[LEECH]);
        c.player.statuses.add(Status::Fangs, 1);
        c.enemies[0].hp = 99;
        c.enemies[0].block = 7;
        set_hand(&mut c, &[CardId::Flurry]);
        play(&mut c, 0, Some(0)); // 3 + 3 blocked, 3rd gets 1 through... 7 block
        assert_eq!(poison_of(&c, 0), 1);
    }

    #[test]
    fn fangs_only_react_to_your_attacks() {
        let mut c = fight(&[LEECH]);
        c.player.statuses.add(Status::Fangs, 1);
        c.enemies[0].hp = 99;
        c.enemies[0].statuses.add(Status::Poison, 3);
        // Poison ticking is not a hit of yours, and neither is Thorns.
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(poison_of(&c, 0), 2, "just the normal tick down");
    }

    #[test]
    fn fangs_do_not_poison_a_target_the_attack_killed() {
        let mut c = fight(&[LEECH, LEECH]);
        c.player.statuses.add(Status::Fangs, 2);
        c.enemies[0].hp = 1;
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        assert_eq!(poison_of(&c, 0), 0);
    }

    #[test]
    fn swift_shadow_makes_later_block_bigger() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::SwiftShadow, CardId::Shroud]);
        play(&mut c, 0, None);
        assert_eq!(c.player.statuses.get(Status::Dexterity), 2);
        play(&mut c, 0, None);
        assert_eq!(c.player.block, 7);
    }

    #[test]
    fn powers_stay_out_of_the_piles_even_across_reshuffles() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Miasma]);
        c.draw.clear();
        c.discard.clear();
        play(&mut c, 0, None);
        for _ in 0..4 {
            c.apply(Action::EndTurn).unwrap();
        }
        let in_piles = c.hand.len() + c.draw.len() + c.discard.len() + c.exhaust.len();
        assert_eq!(in_piles, 0, "nothing else was in this deck");
        assert_eq!(c.in_play.len(), 1);
    }

    #[test]
    fn retained_cards_stay_in_hand() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Slink, CardId::Cut]);
        let slink = c.hand[0];
        c.apply(Action::EndTurn).unwrap();
        assert!(c.hand.contains(&slink));
        assert_eq!(c.hand.len(), 6, "5 new cards plus the retained one");
        assert!(!c.discard.contains(&slink));
        assert_eq!(c.discard.iter().filter(|x| x.id == CardId::Cut).count(), 1);
        // And it is still there a turn later.
        c.apply(Action::EndTurn).unwrap();
        assert!(c.hand.contains(&slink));
    }

    #[test]
    fn ethereal_cards_exhaust_if_unplayed_but_not_if_played() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::FleetingCut, CardId::FleetingCut]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.discard.len(), 1, "a played ethereal card is discarded");
        let events = c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.exhaust.len(), 1, "the unplayed one is exhausted");
        assert!(
            events.iter().any(
                |e| matches!(e, Event::CardExhausted { card } if card.id == CardId::FleetingCut)
            )
        );
    }

    #[test]
    fn innate_cards_open_in_your_hand() {
        let mut deck = vec![CardId::Cut; 20];
        deck.push(CardId::Ambush);
        for n in 0..40 {
            let c = Combat::new(Seed::from_bits(n), 0, &deck, 80, 80, &[LEECH]);
            assert!(
                c.hand.iter().any(|x| x.id == CardId::Ambush),
                "seed {n}: {:?}",
                c.hand
            );
        }
    }

    #[test]
    fn several_innate_cards_all_open_in_hand_and_stay_deterministic() {
        let mut deck = vec![CardId::Cut; 20];
        deck.extend([CardId::Ambush; 3]);
        let a = Combat::new(Seed::from_bits(9), 0, &deck, 80, 80, &[LEECH]);
        let b = Combat::new(Seed::from_bits(9), 0, &deck, 80, 80, &[LEECH]);
        assert_eq!(a.hand, b.hand);
        assert_eq!(a.hand.iter().filter(|x| x.id == CardId::Ambush).count(), 3);
    }

    #[test]
    fn a_deck_without_innate_cards_shuffles_as_before() {
        // The partition must not disturb ordinary decks.
        let a = fight(&[LEECH]);
        let mut expected = haunter_starter_deck();
        expected.sort_by_key(|c| c.def().name);
        let mut got: Vec<CardId> = a.hand.iter().chain(a.draw.iter()).map(|c| c.id).collect();
        got.sort_by_key(|c| c.def().name);
        assert_eq!(got, expected);
    }

    #[test]
    fn energy_and_draw_cards() {
        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::ColdRush, CardId::Slipstream]);
        let draw_before = c.draw.len();
        play(&mut c, 0, None);
        assert_eq!(c.player.energy, 4);
        assert_eq!(c.draw.len(), draw_before - 2);
        assert_eq!(c.exhaust.len(), 1);
        play(&mut c, 0, None); // Slipstream; drawn cards go after it
        assert_eq!(c.player.block, 4);
    }

    #[test]
    fn haunting_gaze_weakens_and_exposes_everyone() {
        let mut c = fight(&[LEECH, LEECH]);
        set_hand(&mut c, &[CardId::HauntingGaze]);
        play(&mut c, 0, None);
        for e in &c.enemies {
            assert_eq!(e.statuses.get(Status::Weak), 1);
            assert_eq!(e.statuses.get(Status::Vulnerable), 1);
        }
    }

    #[test]
    fn ambush_hits_hard() {
        let mut c = fight(&[LEECH]);
        let hp = c.enemies[0].hp;
        set_hand(&mut c, &[CardId::Ambush]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, hp - 8);
    }

    #[test]
    fn every_card_can_be_played_from_a_fresh_fight() {
        for id in CardId::ALL {
            let mut c = fight(&[LEECH, LEECH]);
            set_hand(&mut c, &[id, CardId::Cut, CardId::Shroud]);
            c.player.energy = 4;
            let def = id.def();
            let target = (def.target == CardTarget::Enemy).then_some(0);
            let r = c.apply(Action::PlayCard {
                hand_index: 0,
                target,
            });
            if def.unplayable {
                assert_eq!(r, Err(ActionError::Unplayable), "{id:?}");
                continue;
            }
            assert!(r.is_ok(), "{id:?}: {r:?}");
            // Finish any prompt it opened.
            while matches!(c.phase, Phase::Discarding { .. }) {
                c.apply(Action::Discard { hand_index: 0 }).unwrap();
            }
            // A card that wins the fight leaves nothing to end.
            if c.phase != Phase::Won {
                c.apply(Action::EndTurn).unwrap();
            }
        }
    }

    // ---- the Keeper's relics ---------------------------------------------------

    fn keeper_with_relic(relic: RelicId, hand: &[CardId]) -> Combat {
        let mut c = keeper_fight(&[relic], &[LEECH]);
        set_hand(&mut c, hand);
        c
    }

    #[test]
    fn soot_lens_cheapens_only_big_cards() {
        let c = keeper_with_relic(
            RelicId::SootLens,
            &[CardId::LanternSwing, CardId::Rekindle, CardId::TheLongNight],
        );
        let cost = |i: usize| c.cost_of(&c.hand[i]);
        assert_eq!((cost(0), cost(1), cost(2)), (2, 1, 3));
    }

    #[test]
    fn bottomless_flask_raises_x() {
        let mut c = keeper_with_relic(RelicId::BottomlessFlask, &[CardId::SparkDance]);
        c.enemies[0].hp = 100;
        play(&mut c, 0, Some(0));
        assert_eq!(
            100 - c.enemies[0].hp,
            12,
            "energy 2 is X 3: 2 damage twice, 3 times"
        );
    }

    #[test]
    fn wick_clippings_pay_back_for_exhausting() {
        let mut c = keeper_with_relic(RelicId::WickClippings, &[CardId::TrimTheWick]);
        play(&mut c, 0, None);
        assert_eq!(c.next_turn_energy, 1);
        end_harmlessly(&mut c);
        assert_eq!(c.player.energy, 2 + 1);
    }

    #[test]
    fn banked_flame_carries_up_to_two_energy() {
        for (left, carried) in [(0, 0), (1, 1), (2, 2), (5, 2)] {
            let mut c = keeper_with_relic(RelicId::BankedFlame, &[CardId::Shutter]);
            c.player.energy = left;
            end_harmlessly(&mut c);
            assert_eq!(c.player.energy, 2 + carried, "{left} left");
            assert_eq!(c.next_turn_energy, 0, "only once");
        }
    }

    #[test]
    fn ash_crown_adds_energy_and_makes_free_cards_cost_1() {
        let c = keeper_with_relic(
            RelicId::AshCrown,
            &[CardId::Flare, CardId::Shutter, CardId::SparkDance],
        );
        assert_eq!(c.player.energy, 3);
        assert_eq!(c.cost_of(&c.hand[0]), 1, "Flare is free no more");
        assert_eq!(c.cost_of(&c.hand[1]), 1);
        assert_eq!(c.cost_of(&c.hand[2]), 0, "X is X");
    }

    #[test]
    fn furnace_door_cuts_the_whole_deck_for_the_fight() {
        let mut c = keeper_fight(&[RelicId::FurnaceDoor], &[LEECH]);
        let before = |c: &Combat| -> Vec<(i32, i32)> {
            c.hand
                .iter()
                .map(|x| (x.def().cost, c.cost_of(x)))
                .collect()
        };
        for (printed, now) in before(&c) {
            assert_eq!(now, (printed - 1).max(0));
        }
        end_harmlessly(&mut c);
        assert!(!c.hand.is_empty());
        for (printed, now) in before(&c) {
            assert_eq!(now, (printed - 1).max(0), "still cut on turn 2");
        }
    }

    // ---- Final Wick, Open Flue, Chandelier ---------------------------------------

    #[test]
    fn final_wick_gets_cheaper_with_every_card_played() {
        let mut c = keeper_with(&[
            CardId::FinalWick,
            CardId::Flare,
            CardId::Flare,
            CardId::Kindling,
        ]);
        assert_eq!(c.cost_of(&c.hand[0]), 4);
        play(&mut c, 1, Some(0));
        assert_eq!(c.cost_of(&c.hand[0]), 3);
        assert!(c.can_play(0), "the Flare gave a spare Energy: 3 for 3");
        play(&mut c, 1, Some(0));
        assert_eq!(c.cost_of(&c.hand[0]), 2);
        assert_eq!(c.player.energy, 4);
        c.enemies[0].hp = 100;
        play(&mut c, 0, Some(0));
        assert_eq!(100 - c.enemies[0].hp, 36);
        end_harmlessly(&mut c);
        let wick = CardId::FinalWick.def();
        assert!(wick.cheaper_per_play);
        assert_eq!(
            wick.description(),
            "Deal 36 damage. Costs 1 less for each card played this turn."
        );
    }

    #[test]
    fn open_flue_cuts_a_random_card_at_the_start_of_each_turn() {
        let mut c = keeper_fight(&[], &[LEECH]);
        c.player.statuses.add(Status::OpenTheFlue, 1);
        for _ in 0..3 {
            end_harmlessly(&mut c);
            let cut = c
                .hand
                .iter()
                .filter(|x| c.cost_of(x) + 1 == x.def().cost)
                .count();
            assert_eq!(cut, 1, "one card is cut");
        }
        // Two stacks cut two cards.
        c.player.statuses.add(Status::OpenTheFlue, 1);
        end_harmlessly(&mut c);
        let cut = c
            .hand
            .iter()
            .filter(|x| c.cost_of(x) < x.def().cost)
            .count();
        assert_eq!(cut, 2);
    }

    #[test]
    fn chandelier_burns_the_hand_for_cards_and_energy() {
        let mut c = keeper_with(&[
            CardId::Chandelier,
            CardId::Singe,
            CardId::Singe,
            CardId::Shutter,
        ]);
        play(&mut c, 0, None);
        assert_eq!(c.exhaust.len(), 3);
        assert_eq!(c.player.energy, 3, "spent 2, gained 3");
        assert_eq!(c.hand.len(), 3, "drew as many as it burned");
        assert!(c.discard.iter().any(|x| x.id == CardId::Chandelier));
    }

    #[test]
    fn chandelier_with_an_empty_hand_does_nothing() {
        let mut c = keeper_with(&[CardId::Chandelier]);
        play(&mut c, 0, None);
        assert!(c.exhaust.is_empty() && c.hand.is_empty());
        assert_eq!(c.player.energy, 0, "X spent it all");
    }

    #[test]
    fn chandelier_sets_off_exhaust_relics_for_every_card() {
        let mut c = keeper_with_relic(
            RelicId::WickClippings,
            &[CardId::Chandelier, CardId::Singe, CardId::Singe],
        );
        play(&mut c, 0, None);
        assert_eq!(c.next_turn_energy, 2);
    }

    #[test]
    fn the_new_cards_read_clearly() {
        let text = |id: CardId| id.def().description();
        assert_eq!(
            text(CardId::Chandelier),
            "Exhaust your hand. Draw that many. Gain that much Energy."
        );
        assert_eq!(
            text(CardId::OpenTheFlue),
            "Turn start: a random card in your hand costs 1 less."
        );
        assert_eq!(CardId::Chandelier.def().cost_label(), "X");
    }

    // ---- the Keeper's cards ----------------------------------------------------

    #[test]
    fn x_attacks_hit_x_times() {
        let mut c = keeper_with(&[CardId::SparkDance]);
        let hp = c.enemies[0].hp;
        play(&mut c, 0, Some(0));
        assert_eq!(hp - c.enemies[0].hp, 8, "2 damage twice, X is 2");
        assert_eq!(c.player.energy, 0);

        let mut c = keeper_with(&[CardId::Wildfire]);
        let hp = c.enemies[0].hp;
        play(&mut c, 0, None);
        assert_eq!(hp - c.enemies[0].hp, 4, "2 damage, X is 2");
    }

    #[test]
    fn burn_bright_gives_strength_for_each_x() {
        let mut c = keeper_with(&[CardId::BurnBright]);
        play(&mut c, 0, None);
        assert_eq!(c.player.statuses.get(Status::Strength), 2);
    }

    #[test]
    fn fan_the_flame_is_permanent_strength() {
        let mut c = keeper_with(&[CardId::FanTheFlame]);
        play(&mut c, 0, None);
        assert_eq!(c.player.statuses.get(Status::Strength), 2);
        assert_eq!(CardId::FanTheFlame.def().kind, CardKind::Power);
    }

    #[test]
    fn wick_trimmer_makes_attacks_cheaper_but_not_skills() {
        let mut c = keeper_with(&[CardId::WickTrimmer, CardId::LanternSwing, CardId::Shutter]);
        play(&mut c, 0, None);
        assert_eq!(c.cost_of(&c.hand[0]), 2, "a 3-cost Attack costs 1 less");
        assert_eq!(c.cost_of(&c.hand[1]), 1, "a Skill is unchanged");
    }

    #[test]
    fn cinder_pass_lets_a_heavy_card_through() {
        let mut c = keeper_with(&[CardId::CinderPass, CardId::LanternSwing]);
        assert!(!c.can_play(1));
        play(&mut c, 0, None);
        assert!(c.can_play(0), "3 cost less 2 is 1, and 2 energy is left");
        let hp = c.enemies[0].hp;
        c.enemies[0].hp = 100;
        play(&mut c, 0, Some(0));
        assert_eq!(100 - c.enemies[0].hp, 18);
        assert!(hp > 0);
        assert_eq!(c.player.energy, 1);
    }

    #[test]
    fn energy_cards_move_energy() {
        let mut c = keeper_with(&[CardId::TrimTheWick, CardId::BankTheCoals, CardId::LampOil]);
        play(&mut c, 0, None);
        assert_eq!(c.player.energy, 3);
        assert_eq!(c.exhaust.len(), 1, "Trim Wick exhausts");
        play(&mut c, 0, None);
        play(&mut c, 0, None);
        assert_eq!(c.next_turn_energy, 5);
        assert_eq!(c.player.energy, 1);
    }

    #[test]
    fn guttering_trades_hp_for_energy() {
        let mut c = keeper_with(&[CardId::Guttering]);
        let hp = c.player.hp;
        play(&mut c, 0, None);
        assert_eq!(c.player.hp, hp - 3);
        assert_eq!(c.player.energy, 3, "2 spent 1, gained 2");
    }

    #[test]
    fn rekindle_and_stoke_cut_what_is_in_hand() {
        let mut c = keeper_with(&[CardId::Rekindle, CardId::LanternSwing, CardId::Pyre]);
        play(&mut c, 0, None);
        assert_eq!(c.cost_of(&c.hand[0]), 2);
        assert_eq!(c.cost_of(&c.hand[1]), 2);

        let mut c = keeper_with(&[CardId::Stoke, CardId::LanternSwing]);
        play(&mut c, 0, None);
        assert!(
            c.hand.iter().any(|x| c.cost_of(x) == 2),
            "the costly card is cut"
        );
    }

    #[test]
    fn the_big_hits_hit_big() {
        for (card, damage) in [
            (CardId::LanternSwing, 18),
            (CardId::Pyre, 22),
            (CardId::TheLongNight, 42),
        ] {
            let mut c = keeper_with(&[card]);
            c.player.energy = 4;
            c.enemies[0].hp = 100;
            play(&mut c, 0, Some(0));
            assert_eq!(100 - c.enemies[0].hp, damage, "{card:?}");
        }
    }

    #[test]
    fn the_keepers_cards_read_clearly() {
        let text = |id: CardId| id.def().description();
        assert_eq!(
            text(CardId::Flicker),
            "Deal 2 damage 3 times. Gain 3 Block."
        );
        assert_eq!(
            text(CardId::EmberRain),
            "Deal 3 damage 3 times to ALL enemies. Gain 4 Block."
        );
        assert_eq!(text(CardId::SparkDance), "X times: Deal 2 damage 2 times.");
        assert_eq!(
            text(CardId::Wildfire),
            "X times: Deal 2 damage to ALL enemies."
        );
        assert_eq!(text(CardId::BurnBright), "X times: Gain 1 Strength.");
        assert_eq!(text(CardId::FanTheFlame), "Gain 2 Strength.");
        assert_eq!(text(CardId::WickTrimmer), "Your Attacks cost 1 less.");
        assert_eq!(
            text(CardId::Guttering),
            "Gain 4 Block. Gain 2 Energy. Lose 3 HP. Exhaust."
        );
        assert_eq!(text(CardId::Pyre), "Deal 22 damage. Gain 6 Block. Exhaust.");
    }

    #[test]
    fn the_keeper_can_block_with_more_than_shutter_but_the_starters_are_unchanged() {
        let text = |id: CardId| id.def().description();
        // The starting deck stays as it was.
        assert_eq!(text(CardId::Singe), "Deal 6 damage.");
        assert_eq!(text(CardId::Shutter), "Gain 5 Block.");
        assert_eq!(text(CardId::Kindling), "Gain 1 Energy next turn. Draw 1.");
        assert_eq!(text(CardId::Flare), "Deal 4 damage. Gain 1 Energy.");
        // Some of the cards he is offered block as well.
        for id in [
            CardId::Flicker,
            CardId::LanternSwing,
            CardId::EmberRain,
            CardId::Pyre,
            CardId::ColdFurnace,
            CardId::TheLongNight,
            CardId::TrimTheWick,
            CardId::BankTheCoals,
            CardId::CinderPass,
            CardId::Rekindle,
            CardId::LampOil,
            CardId::Guttering,
        ] {
            assert!(text(id).contains("Block"), "{id:?}: {}", text(id));
            assert!(id.upgraded_def().description().contains("Block"), "{id:?}");
        }
    }

    struct Xorshift(u64);
    impl Xorshift {
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }
    }

    /// Every card in the game, many times over, thrown at the engine: cards
    /// are never lost or duplicated, and nothing panics.
    #[test]
    fn cards_are_conserved_across_random_play_with_every_card() {
        let mut deck: Vec<CardId> = CardId::ALL
            .into_iter()
            .filter(|c| *c != CardId::Sliver)
            .collect();
        deck.extend(CardId::REWARD_POOL);
        for n in 0..24u64 {
            let mut c = Combat::new(
                Seed::from_bits(n * 31 + 5),
                0,
                &deck,
                200,
                200,
                &[LEECH, EnemyKind::RotHound, EnemyKind::BogWisp],
            );
            let mut created =
                count_events(&c.take_events(), |e| matches!(e, Event::CardAdded { .. }));
            let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15 ^ (n + 1));
            for _ in 0..400 {
                if c.is_over() {
                    break;
                }
                let action = match c.phase {
                    Phase::Discarding { .. } => Action::Discard {
                        hand_index: rng.below(c.hand.len() as u64) as usize,
                    },
                    _ => {
                        let playable: Vec<usize> =
                            (0..c.hand.len()).filter(|&i| c.can_play(i)).collect();
                        if playable.is_empty() || rng.below(10) == 0 {
                            Action::EndTurn
                        } else {
                            let i = playable[rng.below(playable.len() as u64) as usize];
                            let living = c.living_enemies();
                            Action::PlayCard {
                                hand_index: i,
                                target: Some(living[rng.below(living.len() as u64) as usize]),
                            }
                        }
                    }
                };
                let events = c
                    .apply(action)
                    .unwrap_or_else(|e| panic!("seed {n}: {action:?}: {e:?}"));
                created += count_events(&events, |e| matches!(e, Event::CardAdded { .. }));

                let total = c.hand.len()
                    + c.draw.len()
                    + c.discard.len()
                    + c.exhaust.len()
                    + c.in_play.len();
                assert_eq!(
                    total,
                    deck.len() + created,
                    "seed {n}: cards lost or duplicated"
                );
                assert!(c.hand.len() <= MAX_HAND, "seed {n}");
                assert!(c.player.energy >= 0, "seed {n}");
                let mut uids: Vec<u32> = c
                    .hand
                    .iter()
                    .chain(&c.draw)
                    .chain(&c.discard)
                    .chain(&c.exhaust)
                    .chain(&c.in_play)
                    .map(|x| x.uid)
                    .collect();
                uids.sort();
                let len = uids.len();
                uids.dedup();
                assert_eq!(uids.len(), len, "seed {n}: duplicate card uid");
            }
        }
    }

    // ---- relics ----------------------------------------------------------

    fn fight_relics(relics: &[RelicId], enemies: &[EnemyKind]) -> Combat {
        Combat::with_relics(seed(), 0, &haunter_starter_deck(), 80, 80, enemies, relics)
    }

    fn keeper_fight(relics: &[RelicId], enemies: &[EnemyKind]) -> Combat {
        Combat::with_base_energy(
            seed(),
            0,
            &haunter_starter_deck(),
            80,
            80,
            enemies,
            relics,
            crate::character::Character::Keeper.base_energy(),
        )
    }

    #[test]
    fn the_keeper_gets_2_energy_every_turn() {
        let mut c = keeper_fight(&[], &[LEECH]);
        assert_eq!(c.player.energy, 2);
        assert_eq!(c.energy_per_turn(), 2);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.energy, 2);
    }

    #[test]
    fn relic_bonuses_add_to_the_characters_base() {
        let c = keeper_fight(&[RelicId::ObsidianCrown], &[LEECH]);
        assert_eq!(c.energy_per_turn(), 3);
        assert_eq!(c.player.energy, 3);
    }

    #[test]
    fn energy_next_turn_arrives_once() {
        let mut c = keeper_fight(&[], &[LEECH]);
        set_hand(&mut c, &[CardId::ProbeEnergyNext]);
        play(&mut c, 0, None);
        assert_eq!(c.player.energy, 1);
        assert_eq!(c.next_turn_energy, 2);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.energy, 4);
        assert_eq!(c.next_turn_energy, 0);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.energy, 2, "only once");
    }

    #[test]
    fn queued_energy_stacks() {
        let mut c = keeper_fight(&[], &[LEECH]);
        set_hand(&mut c, &[CardId::ProbeEnergyNext, CardId::ProbeEnergyNext]);
        play(&mut c, 0, None);
        play(&mut c, 0, None);
        assert_eq!(c.next_turn_energy, 4);
    }

    // ---- cost cuts -------------------------------------------------------------

    fn card_in(c: &Combat, uid: u32) -> Card {
        c.hand
            .iter()
            .chain(&c.discard)
            .chain(&c.draw)
            .find(|x| x.uid == uid)
            .copied()
            .expect("the card is somewhere")
    }

    fn keeper_with(hand: &[CardId]) -> Combat {
        let mut c = keeper_fight(&[], &[LEECH]);
        set_hand(&mut c, hand);
        c
    }

    fn end_harmlessly(c: &mut Combat) {
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
    }

    #[test]
    fn a_heavy_card_needs_a_cut_at_2_energy() {
        let mut c = keeper_with(&[CardId::ProbeHeavy]);
        assert!(!c.can_play(0));
        let before = (c.player.energy, c.hand.clone(), c.enemies[0].hp);
        let attempt = c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0),
        });
        assert!(matches!(attempt, Err(ActionError::NotEnoughEnergy)));
        assert_eq!((c.player.energy, c.hand.clone(), c.enemies[0].hp), before);
        let uid = c.hand[0].uid;
        c.cut_cost(uid, 1, CostUntil::EndOfTurn);
        assert!(c.can_play(0));
        assert_eq!(c.cost_of(&c.hand[0]), 2);
        play(&mut c, 0, Some(0));
        assert_eq!(c.player.energy, 0);
    }

    #[test]
    fn a_turn_cut_ends_with_the_turn() {
        let mut c = keeper_with(&[CardId::ProbeHeavy]);
        let uid = c.hand[0].uid;
        c.cut_cost(uid, 1, CostUntil::EndOfTurn);
        end_harmlessly(&mut c);
        assert_eq!(c.cost_of(&card_in(&c, uid)), 3);
    }

    #[test]
    fn a_turn_cut_survives_a_discard_and_redraw_the_same_turn() {
        let mut c = keeper_with(&[CardId::ProbeHeavy]);
        let uid = c.hand[0].uid;
        c.cut_cost(uid, 1, CostUntil::EndOfTurn);
        let card = c.hand.remove(0);
        c.discard.push(card);
        let card = c.discard.pop().unwrap();
        c.hand.push(card);
        assert_eq!(c.cost_of(&c.hand[0]), 2);
    }

    #[test]
    fn a_combat_cut_follows_the_card_between_piles_and_turns() {
        let mut c = keeper_with(&[CardId::ProbeHeavy]);
        let uid = c.hand[0].uid;
        c.cut_cost(uid, 1, CostUntil::EndOfCombat);
        end_harmlessly(&mut c);
        assert_eq!(c.cost_of(&card_in(&c, uid)), 2);
        end_harmlessly(&mut c);
        assert_eq!(c.cost_of(&card_in(&c, uid)), 2);
    }

    #[test]
    fn costs_never_go_below_zero() {
        let mut c = keeper_with(&[CardId::ProbeHeavy]);
        let uid = c.hand[0].uid;
        c.cut_cost(uid, 5, CostUntil::EndOfTurn);
        assert_eq!(c.cost_of(&c.hand[0]), 0);
    }

    #[test]
    fn cut_next_card_is_used_by_any_card_played() {
        let mut c = keeper_with(&[CardId::ProbeCutNext, CardId::ProbeFree, CardId::ProbeHeavy]);
        play(&mut c, 0, None);
        assert_eq!(c.next_card_cut, 2);
        assert_eq!(c.cost_of(&c.hand[1]), 1);
        play(&mut c, 0, None);
        assert_eq!(c.next_card_cut, 0, "even a free card uses it up");
        assert_eq!(c.cost_of(&c.hand[0]), 3);
    }

    #[test]
    fn an_unused_next_card_cut_is_gone_next_turn() {
        let mut c = keeper_with(&[CardId::ProbeCutNext]);
        play(&mut c, 0, None);
        end_harmlessly(&mut c);
        assert_eq!(c.next_card_cut, 0);
    }

    #[test]
    fn cut_hand_cuts_every_card_in_hand_only() {
        let mut c = keeper_with(&[CardId::ProbeCutHand, CardId::ProbeHeavy, CardId::ProbeHeavy]);
        play(&mut c, 0, None);
        assert!(c.hand.iter().all(|x| c.cost_of(x) == 2));
        c.hand.push(Card {
            uid: 5000,
            id: CardId::ProbeHeavy,
            upgraded: false,
        });
        assert_eq!(c.cost_of(&c.hand[2]), 3, "drawn later: not cut");
    }

    #[test]
    fn cut_random_picks_a_playable_costly_card_and_is_seeded() {
        let pick = || {
            let mut c = keeper_with(&[
                CardId::ProbeCutRandom,
                CardId::ProbeHeavy,
                CardId::ProbeHeavy,
                CardId::ProbeHeavy,
            ]);
            play(&mut c, 0, None);
            let cut: Vec<usize> = (0..c.hand.len())
                .filter(|&i| c.cost_of(&c.hand[i]) == 2)
                .collect();
            assert_eq!(cut.len(), 1);
            cut[0]
        };
        assert_eq!(pick(), pick());
        let mut c = keeper_with(&[CardId::ProbeCutRandom, CardId::ProbeFree]);
        play(&mut c, 0, None);
        assert!(c.cost_cuts.is_empty(), "a free card is not worth cutting");
    }

    #[test]
    fn a_cut_with_nothing_to_cut_draws_no_random_number() {
        let mut played = keeper_with(&[CardId::ProbeCutRandom, CardId::ProbeFree]);
        play(&mut played, 0, None);
        let mut control = keeper_with(&[CardId::ProbeFree]);
        assert_eq!(
            played.rng_shuffle.below(1_000_000),
            control.rng_shuffle.below(1_000_000)
        );
    }

    #[test]
    fn a_relic_and_a_status_discount_attacks() {
        let mut c = keeper_fight(&[RelicId::ProbeLantern], &[LEECH]);
        set_hand(&mut c, &[CardId::ProbeHeavy, CardId::Shroud]);
        assert_eq!(c.cost_of(&c.hand[0]), 2, "the relic");
        assert_eq!(c.cost_of(&c.hand[1]), 1, "a Skill is unchanged");
        c.player.statuses.add(Status::ProbeHush, 1);
        assert_eq!(c.cost_of(&c.hand[0]), 1, "and the status");
        c.player.statuses.add(Status::ProbeHush, 5);
        assert_eq!(c.cost_of(&c.hand[0]), 0);
    }

    #[test]
    fn the_glove_counts_a_card_cut_to_free() {
        let mut c = keeper_fight(&[RelicId::CutpursesGlove], &[LEECH]);
        set_hand(&mut c, &[CardId::Cut]);
        let uid = c.hand[0].uid;
        c.cut_cost(uid, 1, CostUntil::EndOfTurn);
        let events = play(&mut c, 0, Some(0));
        assert!(glowed(&events, RelicId::CutpursesGlove));
        assert_eq!(c.hand.len(), 1, "the Glove drew a card");
    }

    // ---- X cost ----------------------------------------------------------------

    #[test]
    fn an_x_card_spends_everything_and_repeats() {
        let mut c = keeper_with(&[CardId::ProbeX]);
        let hp = c.enemies[0].hp;
        play(&mut c, 0, Some(0));
        assert_eq!(hp - c.enemies[0].hp, 6, "3 damage, twice");
        assert_eq!(c.player.energy, 0);
    }

    #[test]
    fn an_x_card_at_zero_energy_does_nothing_but_is_played() {
        let mut c = keeper_with(&[CardId::ProbeX, CardId::ProbeXExhaust]);
        c.player.energy = 0;
        let (hp, uid, exhausting) = (c.enemies[0].hp, c.hand[0].uid, c.hand[1].uid);
        assert!(c.can_play(0));
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, hp);
        assert!(c.discard.iter().any(|x| x.uid == uid));
        play(&mut c, 0, None);
        assert!(c.exhaust.iter().any(|x| x.uid == exhausting));
    }

    #[test]
    fn a_flat_x_card_resolves_once() {
        let mut c = keeper_with(&[CardId::ProbeXFlat]);
        play(&mut c, 0, None);
        assert_eq!(c.player.block, 5);
        assert_eq!(c.player.energy, 0);
    }

    #[test]
    fn x_bonus_adds_to_x() {
        let mut c = keeper_fight(&[RelicId::ProbeCandle], &[LEECH]);
        set_hand(&mut c, &[CardId::ProbeX, CardId::ProbeX]);
        c.player.energy = 1;
        let hp = c.enemies[0].hp;
        play(&mut c, 0, Some(0));
        assert_eq!(hp - c.enemies[0].hp, 6, "energy 1 and a bonus of 1 is X 2");
        let hp = c.enemies[0].hp;
        play(&mut c, 0, Some(0));
        assert_eq!(
            hp - c.enemies[0].hp,
            3,
            "no energy left: X is just the bonus"
        );
    }

    #[test]
    fn an_x_card_leaves_the_next_card_cut_alone() {
        let mut c = keeper_with(&[CardId::ProbeCutNext, CardId::ProbeX]);
        play(&mut c, 0, None);
        play(&mut c, 0, Some(0));
        assert_eq!(c.next_card_cut, 2);
    }

    #[test]
    fn a_repeating_x_card_can_kill_mid_loop() {
        let mut c = keeper_with(&[CardId::ProbeX]);
        c.enemies[0].hp = 1;
        c.player.energy = 3;
        play(&mut c, 0, Some(0));
        assert_eq!(c.phase, Phase::Won);
    }

    #[test]
    fn cards_played_counts_this_turn_and_resets() {
        let mut c = keeper_with(&[CardId::ProbeFree, CardId::ProbeFree, CardId::ProbeFree]);
        assert_eq!(c.cards_played, 0);
        play(&mut c, 0, None);
        play(&mut c, 0, None);
        assert_eq!(c.cards_played, 2);
        end_harmlessly(&mut c);
        assert_eq!(c.cards_played, 0);
    }

    #[test]
    fn a_relic_hears_every_exhausted_card() {
        // Played and exhausted:
        let mut c = keeper_fight(&[RelicId::ProbeAsh], &[LEECH]);
        set_hand(&mut c, &[CardId::Siphon]);
        play(&mut c, 0, None);
        assert_eq!(c.next_turn_energy, 1);
        // Ethereal at the end of the turn:
        let mut c = keeper_fight(&[RelicId::ProbeAsh], &[LEECH]);
        set_hand(&mut c, &[CardId::Haze]);
        end_harmlessly(&mut c);
        assert_eq!(
            c.player.energy, 3,
            "2 base and 1 queued by the exhausted Haze"
        );
    }

    #[test]
    fn the_lanterns_discount_is_for_the_first_card_each_turn() {
        let mut c = keeper_fight(&[RelicId::KeepersLantern], &[LEECH]);
        c.enemies[0].hp = 100;
        set_hand(&mut c, &[CardId::Singe, CardId::Singe, CardId::Singe]);
        assert_eq!(c.cost_of(&c.hand[0]), 0);
        play(&mut c, 0, Some(0));
        assert_eq!(c.player.energy, 2, "the first card was free");
        assert_eq!(c.cost_of(&c.hand[0]), 1);
        play(&mut c, 0, Some(0));
        assert_eq!(c.player.energy, 1);
        end_harmlessly(&mut c);
        set_hand(&mut c, &[CardId::Singe]);
        assert_eq!(c.cost_of(&c.hand[0]), 0, "back next turn");
    }

    #[test]
    fn the_haunter_still_gets_3() {
        let c = fight(&[LEECH]);
        assert_eq!(c.base_energy, ENERGY_PER_TURN);
        assert_eq!(c.player.energy, 3);
    }

    fn glowed(events: &[Event], relic: RelicId) -> bool {
        events.contains(&Event::RelicTriggered { relic })
    }

    #[test]
    fn quiet_bell_blocks_when_the_discard_pile_is_reshuffled() {
        let mut c = fight_relics(&[RelicId::QuietBell], &[LEECH]);
        c.draw.clear();
        c.discard = vec![
            Card {
                uid: 70,
                id: CardId::Cut,
                upgraded: false,
            },
            Card {
                uid: 71,
                id: CardId::Cut,
                upgraded: false,
            },
            Card {
                uid: 72,
                id: CardId::Cut,
                upgraded: false,
            },
        ];
        set_hand(&mut c, &[CardId::Siphon]);
        let events = play(&mut c, 0, None);
        assert!(events.contains(&Event::Shuffled));
        assert!(glowed(&events, RelicId::QuietBell));
        assert_eq!(c.player.block, 4);
    }

    #[test]
    fn quiet_bell_stays_quiet_without_a_reshuffle() {
        let mut c = fight_relics(&[RelicId::QuietBell], &[LEECH]);
        set_hand(&mut c, &[CardId::Siphon]);
        play(&mut c, 0, None);
        assert_eq!(c.player.block, 0);
    }

    #[test]
    fn whetstone_chip_boosts_only_the_first_attack_of_the_fight() {
        let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH]);
        c.enemies[0].hp = 99;
        set_hand(&mut c, &[CardId::Shroud, CardId::Cut, CardId::Cut]);
        play(&mut c, 0, None); // a Skill doesn't use it up
        let events = play(&mut c, 0, Some(0));
        assert!(glowed(&events, RelicId::WhetstoneChip));
        assert_eq!(c.enemies[0].hp, 99 - 10, "6 + 4");
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, 99 - 10 - 6, "only the first");
    }

    #[test]
    fn whetstone_chip_counts_strength_and_vulnerable() {
        let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH]);
        c.enemies[0].hp = 99;
        c.player.statuses.add(Status::Strength, 2);
        c.enemies[0].statuses.add(Status::Vulnerable, 1);
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        // (6 + 4 + 2) * 1.5
        assert_eq!(c.enemies[0].hp, 99 - 18);
    }

    #[test]
    fn whetstone_chip_boosts_every_hit_on_every_target_of_the_first_attack() {
        let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH, LEECH]);
        c.enemies[0].hp = 99;
        c.enemies[1].hp = 99;
        set_hand(&mut c, &[CardId::Gale]);
        play(&mut c, 0, None);
        assert_eq!((c.enemies[0].hp, c.enemies[1].hp), (99 - 8, 99 - 8));

        let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH]);
        c.enemies[0].hp = 99;
        set_hand(&mut c, &[CardId::Flurry]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, 99 - 3 * (3 + 4), "each of the three hits");
    }

    #[test]
    fn whetstone_chip_is_not_wasted_on_a_card_that_misses_everything() {
        // It is used up by the first Attack played, but never leaks into
        // later damage from something else.
        let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH, LEECH]);
        c.enemies[0].hp = 1;
        c.enemies[1].hp = 99;
        set_hand(&mut c, &[CardId::Cut, CardId::Skitter]);
        play(&mut c, 0, Some(0)); // kills enemy 0 using the bonus
        play(&mut c, 0, Some(1));
        assert_eq!(c.enemies[1].hp, 99 - 4, "2 x 2, no leftover bonus");
    }

    #[test]
    fn cutpurses_glove_draws_on_the_first_free_card_each_turn() {
        let mut c = fight_relics(&[RelicId::CutpursesGlove], &[LEECH]);
        c.enemies[0].hp = 99;
        set_hand(&mut c, &[CardId::Sting, CardId::Sting, CardId::Cut]);
        let events = play(&mut c, 0, Some(0));
        assert!(glowed(&events, RelicId::CutpursesGlove));
        assert_eq!(c.hand.len(), 3, "2 left + 1 drawn");
        let events = play(&mut c, 0, Some(0));
        assert!(
            !glowed(&events, RelicId::CutpursesGlove),
            "only once a turn"
        );
        assert_eq!(c.hand.len(), 2);
        // Paid cards don't count.
        play(&mut c, 0, Some(0)); // Cut (cost 1)
        c.apply(Action::EndTurn).unwrap();
        set_hand(&mut c, &[CardId::Sting]);
        let before = c.hand.len();
        play(&mut c, 0, Some(0));
        assert_eq!(c.hand.len(), before - 1 + 1, "a new turn resets it");
    }

    #[test]
    fn widows_comb_spreads_poison_from_a_dying_enemy() {
        let mut c = fight_relics(&[RelicId::WidowsComb], &[LEECH, LEECH, LEECH]);
        c.enemies[0].hp = 1;
        c.enemies[0].statuses.add(Status::Poison, 5);
        c.enemies[1].statuses.add(Status::Poison, 2);
        c.enemies[2].hp = 0; // already dead: gets nothing
        set_hand(&mut c, &[CardId::Cut]);
        let events = play(&mut c, 0, Some(0));
        assert!(glowed(&events, RelicId::WidowsComb));
        assert_eq!(poison_of(&c, 1), 7);
        assert_eq!(poison_of(&c, 2), 0);
    }

    #[test]
    fn widows_comb_works_when_poison_itself_kills() {
        let mut c = fight_relics(&[RelicId::WidowsComb], &[LEECH, LEECH]);
        c.enemies[0].hp = 3;
        c.enemies[0].statuses.add(Status::Poison, 5);
        c.enemies[1].hp = 99;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].hp, 0);
        // 5 from the dead one, then one tick of it (5 -> 4)... on its own turn.
        assert!(poison_of(&c, 1) >= 4, "{}", poison_of(&c, 1));
    }

    #[test]
    fn without_widows_comb_poison_dies_with_the_enemy() {
        let mut c = fight(&[LEECH, LEECH]);
        c.enemies[0].hp = 1;
        c.enemies[0].statuses.add(Status::Poison, 5);
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        assert_eq!(poison_of(&c, 1), 0);
    }

    #[test]
    fn widows_comb_has_nothing_to_spread_to_for_the_last_enemy() {
        let mut c = fight_relics(&[RelicId::WidowsComb], &[LEECH]);
        c.enemies[0].hp = 1;
        c.enemies[0].statuses.add(Status::Poison, 5);
        set_hand(&mut c, &[CardId::Cut]);
        let events = play(&mut c, 0, Some(0));
        assert!(!glowed(&events, RelicId::WidowsComb));
        assert_eq!(c.phase, Phase::Won);
    }

    #[test]
    fn stillwater_pearl_keeps_block_across_turns() {
        let mut c = fight_relics(&[RelicId::StillwaterPearl], &[LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker; // not an attack
        set_hand(&mut c, &[CardId::Shroud]);
        play(&mut c, 0, None);
        assert_eq!(c.player.block, 5);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.block, 5, "it did not expire");
        set_hand(&mut c, &[CardId::Shroud]);
        play(&mut c, 0, None);
        assert_eq!(c.player.block, 10, "and it stacks");
    }

    #[test]
    fn the_pearl_keeps_at_most_12_block() {
        let mut c = fight_relics(&[RelicId::StillwaterPearl], &[LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.player.block = 30;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.block, KEPT_BLOCK);
        assert_eq!(KEPT_BLOCK, 12);
        c.player.block = 7;
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.block, 7, "less than the cap is all kept");
    }

    #[test]
    fn block_expires_normally_without_the_pearl() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        set_hand(&mut c, &[CardId::Shroud]);
        play(&mut c, 0, None);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.block, 0);
    }

    #[test]
    fn obsidian_crown_trades_a_card_for_an_energy() {
        let mut c = fight_relics(&[RelicId::ObsidianCrown], &[LEECH]);
        assert_eq!(c.player.energy, 4);
        assert_eq!(c.hand.len(), 4);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.energy, 4);
        assert_eq!(c.hand.len(), 4);
    }

    #[test]
    fn bloodied_banner_starts_each_fight_with_strength() {
        let c = fight_relics(&[RelicId::BloodiedBanner], &[LEECH]);
        assert_eq!(c.player.statuses.get(Status::Strength), 3);
    }

    #[test]
    fn overfull_satchel_draws_more_every_turn_but_hurts_once_per_combat() {
        let mut c = fight_relics(&[RelicId::OverfullSatchel], &[LEECH]);
        assert_eq!(c.hand.len(), 7);
        assert_eq!(c.player.hp, 77);
        c.enemies[0].intent = EnemyMove::WispFlicker; // harmless
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, 77, "not again at the next turn");
        assert_eq!(c.hand.len(), 7);
    }

    #[test]
    fn overfull_satchel_can_be_the_death_of_you() {
        let mut c = Combat::with_relics(
            seed(),
            0,
            &haunter_starter_deck(),
            3,
            80,
            &[LEECH],
            &[RelicId::OverfullSatchel],
        );
        assert_eq!(c.phase, Phase::Lost);
        assert_eq!(c.player.hp, 0);
        assert!(c.take_events().contains(&Event::Defeat));
    }

    #[test]
    fn gnaw_costs_hp_that_block_does_not_stop() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        set_hand(&mut c, &[CardId::Gnaw, CardId::Gnaw]);
        c.player.block = 20;
        let hp = c.player.hp;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, hp - 4);
    }

    #[test]
    fn haze_is_exhausted_at_end_of_turn_and_costs_nothing() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        set_hand(&mut c, &[CardId::Haze]);
        let hp = c.player.hp;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, hp);
        assert!(c.exhaust.iter().any(|x| x.id == CardId::Haze));
        assert!(!c.discard.iter().any(|x| x.id == CardId::Haze));
    }

    #[test]
    fn torpor_slows_only_the_next_draw() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        set_hand(&mut c, &[CardId::Torpor, CardId::Torpor]);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.hand.len(), 1, "5 drawn, less 2 for each Torpor");
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.hand.len(), 5, "back to normal");
    }

    #[test]
    fn chalice_of_rot_poisons_every_enemy_from_the_start() {
        let c = fight_relics(&[RelicId::ChaliceOfRot], &[LEECH, EnemyKind::BogWisp]);
        assert_eq!(poison_of(&c, 0), 4);
        assert_eq!(poison_of(&c, 1), 4);
    }

    #[test]
    fn the_chalices_poison_actually_hurts() {
        let mut c = fight_relics(&[RelicId::ChaliceOfRot], &[EnemyKind::RotHound]);
        let hp = c.enemies[0].hp;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].hp, hp - 4);
    }

    #[test]
    fn relics_stack_without_trouble() {
        for relics in [
            &RelicId::ALL[..],
            &[
                RelicId::ObsidianCrown,
                RelicId::OverfullSatchel,
                RelicId::StillwaterPearl,
            ][..],
        ] {
            let mut c = fight_relics(relics, &[LEECH, EnemyKind::RotHound]);
            for _ in 0..6 {
                if c.is_over() {
                    break;
                }
                let playable: Vec<usize> = (0..c.hand.len()).filter(|&i| c.can_play(i)).collect();
                if let Some(&i) = playable.first() {
                    let target = c.living_enemies().first().copied();
                    let _ = c.apply(Action::PlayCard {
                        hand_index: i,
                        target,
                    });
                    while matches!(c.phase, Phase::Discarding { .. }) {
                        c.apply(Action::Discard { hand_index: 0 }).unwrap();
                    }
                }
                if !c.is_over() {
                    c.apply(Action::EndTurn).unwrap();
                }
            }
        }
    }

    // ---- new enemy mechanics ------------------------------------------

    fn kinds_alive(c: &Combat) -> Vec<EnemyKind> {
        c.enemies
            .iter()
            .filter(|e| e.is_alive())
            .map(|e| e.kind)
            .collect()
    }

    fn acted(events: &[Event], enemy: usize) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::EnemyActed { enemy: x, .. } if *x == enemy))
    }

    #[test]
    fn burn_cannot_be_played_and_bites_at_the_end_of_your_turn() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        set_hand(&mut c, &[CardId::Burn, CardId::Burn, CardId::Cut]);
        assert!(!c.can_play(0));
        assert_eq!(
            c.apply(Action::PlayCard {
                hand_index: 0,
                target: None
            }),
            Err(ActionError::Unplayable)
        );
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, 80 - 4, "2 each");
        assert_eq!(
            c.discard.iter().filter(|x| x.id == CardId::Burn).count(),
            2,
            "they go to the discard pile like anything else"
        );
    }

    #[test]
    fn burn_is_soaked_up_by_block() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        set_hand(&mut c, &[CardId::Burn, CardId::Burn]);
        c.player.block = 3;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, 80 - 1, "4 damage, 3 blocked");
    }

    #[test]
    fn burn_can_kill_and_can_be_discarded_away() {
        let mut c = fight(&[LEECH]);
        c.player.hp = 2;
        set_hand(&mut c, &[CardId::Burn]);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.phase, Phase::Lost);

        let mut c = fight(&[LEECH]);
        set_hand(&mut c, &[CardId::Fade, CardId::Burn]);
        play(&mut c, 0, None);
        assert!(c.hand.is_empty(), "the only card left was discarded");
        assert!(c.discard.iter().any(|x| x.id == CardId::Burn));
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, 80, "discarded in time, so it never bites");
    }

    #[test]
    fn dust_shuffles_a_burn_into_your_discard_pile() {
        let mut c = fight(&[EnemyKind::CinderMoth]);
        c.enemies[0].intent = EnemyMove::MothDust;
        let events = c.apply(Action::EndTurn).unwrap();
        let burns = |c: &Combat| {
            c.hand
                .iter()
                .chain(&c.draw)
                .chain(&c.discard)
                .filter(|x| x.id == CardId::Burn)
                .count()
        };
        assert_eq!(burns(&c), 1);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::CardAdded { card } if card.id == CardId::Burn))
        );
    }

    #[test]
    fn a_rat_steals_a_card_and_the_thief_gives_it_back_when_killed() {
        let mut c = fight(&[EnemyKind::GutterRat]);
        c.enemies[0].hp = 99;
        c.enemies[0].intent = EnemyMove::RatSteal;
        let total = |c: &Combat| {
            c.hand.len()
                + c.draw.len()
                + c.discard.len()
                + c.exhaust.len()
                + c.enemies.iter().filter(|e| e.stolen.is_some()).count()
        };
        let before = total(&c);
        let events = c.apply(Action::EndTurn).unwrap();
        let stolen = c.enemies[0].stolen.expect("it stole something");
        assert!(events.contains(&Event::CardStolen {
            enemy: 0,
            card: stolen
        }));
        assert_eq!(total(&c), before, "nothing lost: the rat is holding it");
        assert!(
            ![&c.hand, &c.draw, &c.discard]
                .iter()
                .any(|p| p.contains(&stolen))
        );

        // Kill it.
        c.enemies[0].hp = 1;
        set_hand(&mut c, &[CardId::Cut]);
        let events = play(&mut c, 0, Some(0));
        assert!(events.contains(&Event::CardReturned { card: stolen }));
        assert!(c.discard.contains(&stolen));
        assert!(c.enemies[0].stolen.is_none());
    }

    #[test]
    fn a_rat_holding_a_card_does_not_steal_a_second_one() {
        let mut c = fight(&[EnemyKind::GutterRat]);
        c.enemies[0].hp = 99;
        c.enemies[0].intent = EnemyMove::RatSteal;
        c.apply(Action::EndTurn).unwrap();
        let first = c.enemies[0].stolen;
        c.enemies[0].intent = EnemyMove::RatSteal;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].stolen, first);
    }

    #[test]
    fn stealing_from_empty_piles_does_nothing() {
        let mut c = fight(&[EnemyKind::GutterRat]);
        c.enemies[0].intent = EnemyMove::RatSteal;
        c.draw.clear();
        c.discard.clear();
        c.hand.clear();
        c.apply(Action::EndTurn).unwrap();
        assert!(c.enemies[0].stolen.is_none());
    }

    #[test]
    fn thorns_hurt_you_for_each_hit_unless_block_soaks_them_up() {
        let mut c = fight(&[EnemyKind::DrownedWarden]);
        c.enemies[0].hp = 99;
        c.enemies[0].statuses.add(Status::Thorns, 2);
        c.player.block = 3;
        set_hand(&mut c, &[CardId::Cut, CardId::Flurry]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.player.hp, 80, "2 damage, all blocked");
        assert_eq!(c.player.block, 1);
        play(&mut c, 0, Some(0));
        assert_eq!(c.player.hp, 80 - 5, "three hits, 2 each, 1 blocked");
        assert_eq!(c.player.block, 0);
    }

    #[test]
    fn thorns_still_bite_when_the_blow_kills_and_poison_never_triggers_them() {
        let mut c = fight(&[EnemyKind::DrownedWarden, LEECH]);
        c.enemies[0].hp = 1;
        c.enemies[0].statuses.add(Status::Thorns, 3);
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.player.hp, 77);

        let mut c = fight(&[EnemyKind::DrownedWarden]);
        c.enemies[0].hp = 50;
        c.enemies[0].statuses.add(Status::Thorns, 3);
        c.enemies[0].statuses.add(Status::Poison, 5);
        c.enemies[0].intent = EnemyMove::WardenGuard;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, 80, "poison ticks don't count as attacks");
    }

    #[test]
    fn the_warden_gains_thorns_when_it_guards() {
        let mut c = fight(&[EnemyKind::DrownedWarden]);
        assert_eq!(c.enemies[0].intent, EnemyMove::WardenGuard);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].statuses.get(Status::Thorns), 1);
        assert_eq!(c.enemies[0].intent, EnemyMove::WardenSmash);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].intent, EnemyMove::WardenGuard);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].statuses.get(Status::Thorns), 2, "it stacks");
    }

    #[test]
    fn the_pilgrim_grows_stronger_every_turn() {
        let mut c = Combat::new(
            seed(),
            0,
            &haunter_starter_deck(),
            200,
            200,
            &[EnemyKind::HollowPilgrim],
        );
        assert_eq!(c.enemies[0].intent, EnemyMove::PilgrimChant);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].statuses.get(Status::Ritual), 1);
        assert_eq!(c.enemies[0].statuses.get(Status::Strength), 1);
        let mut hp = c.player.hp;
        for expected in [5, 6, 7, 8] {
            c.apply(Action::EndTurn).unwrap();
            assert_eq!(hp - c.player.hp, expected);
            hp = c.player.hp;
        }
    }

    #[test]
    fn croak_strengthens_the_toads_allies_but_not_the_toad() {
        let mut c = fight(&[EnemyKind::LanternToad, LEECH, EnemyKind::RotHound]);
        c.enemies[0].intent = EnemyMove::ToadCroak;
        c.enemies[1].intent = EnemyMove::WispFlicker;
        c.enemies[2].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].statuses.get(Status::Strength), 0);
        assert_eq!(c.enemies[1].statuses.get(Status::Strength), 1);
        assert_eq!(c.enemies[2].statuses.get(Status::Strength), 1);
        assert_eq!(c.enemies[0].block, 6, "it guards itself instead");
    }

    #[test]
    fn croak_skips_the_dead() {
        let mut c = fight(&[EnemyKind::LanternToad, LEECH]);
        c.enemies[1].hp = 0;
        c.enemies[0].intent = EnemyMove::ToadCroak;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[1].statuses.get(Status::Strength), 0);
    }

    #[test]
    fn a_dying_spore_cluster_leaves_two_sporelings() {
        let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
        c.enemies[0].hp = 3;
        set_hand(&mut c, &[CardId::Cut]);
        let events = play(&mut c, 0, Some(0));
        assert!(events.contains(&Event::EnemyDied { enemy: 0 }));
        // One where it stood, one in a new place at the end of the field.
        for slot in [0, 2] {
            assert!(events.contains(&Event::EnemySpawned {
                enemy: slot,
                kind: EnemyKind::Sporeling
            }));
        }
        assert_eq!(c.enemies.len(), 3);
        let (lo, hi) = EnemyKind::Sporeling.hp_range();
        for slot in [0, 2] {
            assert_eq!(c.enemies[slot].kind, EnemyKind::Sporeling);
            assert!((lo..=hi).contains(&c.enemies[slot].hp));
        }
        assert_eq!(c.enemies[1].kind, LEECH);
        assert_eq!(c.phase, Phase::PlayerTurn);
    }

    #[test]
    fn the_second_sporeling_uses_an_empty_slot_before_making_a_new_one() {
        let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
        c.enemies[1].hp = 0;
        c.enemies[0].hp = 3;
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies.len(), 2, "no new slot needed");
        assert!(c.enemies.iter().all(|e| e.kind == EnemyKind::Sporeling));
    }

    #[test]
    fn the_field_never_grows_past_the_limit() {
        let mut c = fight(&[EnemyKind::SporeCluster, EnemyKind::SporeCluster, LEECH]);
        set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
        c.player.energy = 9;
        c.enemies[0].hp = 1;
        c.enemies[1].hp = 1;
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies.len(), 4);
        play(&mut c, 0, Some(1));
        assert_eq!(c.enemies.len(), MAX_ENEMIES);
        let sporelings = c
            .enemies
            .iter()
            .filter(|e| e.kind == EnemyKind::Sporeling)
            .count();
        assert_eq!(sporelings, 3, "the fourth had nowhere to go");
    }

    #[test]
    fn spawned_enemies_are_stunned_and_skip_their_first_turn() {
        let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
        c.enemies[0].hp = 3;
        c.enemies[1].intent = EnemyMove::WispFlicker;
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        for slot in [0, 2] {
            assert_eq!(c.enemies[slot].statuses.get(Status::Stunned), 1);
        }
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(!acted(&events, 0) && !acted(&events, 2), "stunned");
        assert_eq!(c.player.hp, 80, "they did nothing");
        for slot in [0, 2] {
            assert_eq!(c.enemies[slot].statuses.get(Status::Stunned), 0, "served");
        }
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(acted(&events, 0) && acted(&events, 2));
    }

    #[test]
    fn poison_still_hurts_a_stunned_enemy() {
        let mut c = fight(&[LEECH, LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.enemies[1].intent = EnemyMove::WispFlicker;
        c.enemies[0].statuses.add(Status::Stunned, 1);
        c.enemies[0].statuses.add(Status::Poison, 3);
        let hp = c.enemies[0].hp;
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(!acted(&events, 0), "still stunned");
        assert_eq!(c.enemies[0].hp, hp - 3, "poison ticked");
        assert_eq!(poison_of(&c, 0), 2, "and wore down");
        assert_eq!(c.enemies[0].statuses.get(Status::Stunned), 0, "stun served");
    }

    #[test]
    fn poison_can_kill_a_stunned_enemy() {
        let mut c = fight(&[LEECH]);
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.enemies[0].statuses.add(Status::Stunned, 1);
        c.enemies[0].statuses.add(Status::Poison, 99);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.phase, Phase::Won);
    }

    #[test]
    fn killing_the_only_cluster_does_not_win_until_both_sporelings_die() {
        let mut c = fight(&[EnemyKind::SporeCluster]);
        c.enemies[0].hp = 1;
        c.player.energy = 9;
        set_hand(&mut c, &[CardId::Cut, CardId::Cut, CardId::Cut]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies.len(), 2);
        assert_eq!(c.phase, Phase::PlayerTurn, "the Sporelings are still there");
        c.enemies[0].hp = 1;
        c.enemies[1].hp = 1;
        play(&mut c, 0, Some(0));
        assert_eq!(c.phase, Phase::PlayerTurn, "one is left");
        let events = play(&mut c, 0, Some(1));
        assert_eq!(c.phase, Phase::Won);
        assert!(events.contains(&Event::Victory));
    }

    #[test]
    fn a_multi_hit_attack_does_not_spill_onto_the_new_sporelings() {
        let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
        c.enemies[0].hp = 3;
        set_hand(&mut c, &[CardId::Flurry]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].kind, EnemyKind::Sporeling);
        assert_eq!(c.enemies[0].hp, c.enemies[0].max_hp, "untouched");
    }

    #[test]
    fn a_cluster_killed_by_poison_on_its_turn_spawns_a_sporeling_that_waits() {
        let mut c = fight(&[EnemyKind::SporeCluster, LEECH]);
        c.enemies[0].hp = 1;
        c.enemies[0].statuses.add(Status::Poison, 5);
        c.enemies[1].intent = EnemyMove::WispFlicker;
        let events = c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.enemies[0].kind, EnemyKind::Sporeling);
        assert!(!acted(&events, 0), "a newcomer sits out its first phase");
        assert_eq!(c.player.hp, 80);
        // It acts the turn after.
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(acted(&events, 0));
    }

    #[test]
    fn killing_a_twin_bell_enrages_the_other() {
        let mut c = fight(&[EnemyKind::TwinBell, EnemyKind::TwinBell]);
        c.enemies[0].hp = 1;
        c.enemies[1].hp = 99;
        set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
        let events = play(&mut c, 0, Some(0));
        assert!(events.contains(&Event::Enraged { enemy: 1 }));
        assert_eq!(c.enemies[1].statuses.get(Status::Strength), 2);
        // Killing the last one just wins.
        c.enemies[1].hp = 1;
        let events = play(&mut c, 0, Some(1));
        assert!(!events.iter().any(|e| matches!(e, Event::Enraged { .. })));
        assert_eq!(c.phase, Phase::Won);
    }

    #[test]
    fn a_lone_bell_is_not_linked_to_a_different_enemy() {
        let mut c = fight(&[EnemyKind::TwinBell, LEECH]);
        c.enemies[0].hp = 1;
        set_hand(&mut c, &[CardId::Cut]);
        let events = play(&mut c, 0, Some(0));
        assert!(!events.iter().any(|e| matches!(e, Event::Enraged { .. })));
        assert_eq!(c.enemies[1].statuses.get(Status::Strength), 0);
    }

    fn boss_fight() -> Combat {
        Combat::new(
            seed(),
            0,
            &haunter_starter_deck(),
            500,
            500,
            EncounterId::MotherMire.enemies(),
        )
    }

    #[test]
    fn mother_mire_enters_new_phases_and_gets_stronger() {
        let mut c = boss_fight();
        assert_eq!(c.enemies[1].kind, EnemyKind::MotherMire);
        c.enemies[1].max_hp = 130;
        c.enemies[1].hp = 90;
        set_hand(&mut c, &[CardId::Cut, CardId::Cut, CardId::Cut]);
        let events = play(&mut c, 0, Some(1)); // 84: past two thirds
        assert!(events.contains(&Event::PhaseChanged { enemy: 1, phase: 2 }));
        assert_eq!(c.enemies[1].statuses.get(Status::Strength), 2);
        // A later hit that stays in the same phase does not repeat it.
        let events = play(&mut c, 0, Some(1));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::PhaseChanged { .. }))
        );
        c.enemies[1].hp = 42;
        let events = play(&mut c, 0, Some(1)); // 36: under a third
        assert!(events.contains(&Event::PhaseChanged { enemy: 1, phase: 3 }));
        assert_eq!(c.enemies[1].statuses.get(Status::Strength), 4);
    }

    #[test]
    fn a_huge_blow_skips_straight_to_the_last_phase_once() {
        let mut c = boss_fight();
        c.enemies[1].max_hp = 130;
        c.enemies[1].hp = 100;
        c.enemies[1].hp -= 80; // as if one enormous hit landed
        set_hand(&mut c, &[CardId::Cut]);
        let events = play(&mut c, 0, Some(1));
        let phases: Vec<u8> = events
            .iter()
            .filter_map(|e| match e {
                Event::PhaseChanged { phase, .. } => Some(*phase),
                _ => None,
            })
            .collect();
        assert_eq!(phases, vec![3]);
        assert_eq!(c.enemies[1].statuses.get(Status::Strength), 2);
    }

    #[test]
    fn mother_mire_raises_a_fallen_leech_and_it_waits_a_turn() {
        let mut c = boss_fight();
        c.enemies[0].hp = 1;
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        assert!(!c.enemies[0].is_alive());
        c.enemies[1].hp = 999;
        c.enemies[1].intent = EnemyMove::MireSummon;
        c.enemies[2].intent = EnemyMove::WispFlicker;
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(events.contains(&Event::EnemySpawned {
            enemy: 0,
            kind: EnemyKind::MireLeech
        }));
        assert!(c.enemies[0].is_alive());
        assert!(!acted(&events, 0));
    }

    #[test]
    fn summoned_enemies_are_minions_and_flee_when_the_last_other_enemy_falls() {
        let mut c = boss_fight();
        assert!(
            c.enemies.iter().all(|e| !e.minion),
            "the opening ones aren't"
        );
        c.enemies[0].hp = 1;
        c.enemies[2].hp = 1;
        set_hand(&mut c, &[CardId::Cut, CardId::Cut]);
        play(&mut c, 0, Some(0));
        play(&mut c, 0, Some(2));
        c.enemies[1].intent = EnemyMove::MireSummon;
        c.apply(Action::EndTurn).unwrap();
        assert!(c.enemies[0].is_alive() && c.enemies[0].minion);
        assert!(!c.enemies[1].minion);
        assert!(!c.is_over(), "she is still up");

        let kills = c.kills;
        c.enemies[1].hp = 1;
        c.enemies[1].block = 0;
        set_hand(&mut c, &[CardId::Cut]);
        let events = play(&mut c, 0, Some(1));
        assert_eq!(c.phase, Phase::Won);
        assert!(events.contains(&Event::EnemyFled { enemy: 0 }));
        assert!(events.contains(&Event::Victory));
        assert!(!c.enemies[0].is_alive());
        assert_eq!(c.kills, kills + 1, "only she counts as a kill");
    }

    #[test]
    fn spore_splits_are_not_minions() {
        let mut c = fight(&[EnemyKind::SporeCluster]);
        c.enemies[0].hp = 1;
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(0));
        assert!(!c.is_over(), "the Sporelings still fight");
        assert!(c.enemies.iter().filter(|e| e.is_alive()).all(|e| !e.minion));
    }

    #[test]
    fn block_is_used_up_by_the_enemies_in_order() {
        let mut c = fight(&[
            EnemyKind::RotHound,
            EnemyKind::RotHound,
            EnemyKind::HollowPilgrim,
        ]);
        c.enemies[0].intent = EnemyMove::HoundLunge; // 3 x 2 = 6
        c.enemies[1].intent = EnemyMove::HoundLunge;
        c.enemies[2].intent = EnemyMove::PilgrimChant; // no attack
        c.player.block = 0;
        assert_eq!(c.attacks_getting_through(), vec![true, true, false]);
        c.player.block = 6;
        assert_eq!(c.attacks_getting_through(), vec![false, true, false]);
        c.player.block = 11;
        assert_eq!(c.attacks_getting_through(), vec![false, true, false]);
        c.player.block = 12;
        assert_eq!(c.attacks_getting_through(), vec![false, false, false]);
        // A stunned enemy doesn't attack, so it doesn't use any Block.
        c.player.block = 6;
        c.enemies[0].statuses.add(Status::Stunned, 1);
        assert_eq!(c.attacks_getting_through(), vec![false, false, false]);
    }

    #[test]
    fn a_summon_into_a_slot_she_has_not_reached_yet_also_waits() {
        let mut c = boss_fight();
        c.enemies[2].hp = 1;
        set_hand(&mut c, &[CardId::Cut]);
        play(&mut c, 0, Some(2));
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.enemies[1].intent = EnemyMove::MireSummon;
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(c.enemies[2].is_alive());
        assert!(!acted(&events, 2), "slot 2 comes after hers but is new");
    }

    #[test]
    fn mother_mire_cannot_summon_without_a_free_slot() {
        let mut c = boss_fight();
        c.enemies[1].intent = EnemyMove::MireSummon;
        let before = kinds_alive(&c);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(kinds_alive(&c), before);
    }

    #[test]
    fn mother_mire_lands_her_big_blow_on_the_fourth_turn() {
        let mut c = boss_fight();
        for turn in 1..=3 {
            assert_ne!(c.enemies[1].intent, EnemyMove::MireCrush, "turn {turn}");
            c.apply(Action::EndTurn).unwrap();
        }
        assert_eq!(c.enemies[1].intent, EnemyMove::MireCrush, "telegraphed");
        let intent = c.intent(1);
        let (dmg, hits) = intent.attack.unwrap();
        assert_eq!(hits, 1);
        assert!(dmg >= 20, "{dmg}");
        let hp = c.player.hp;
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(events.contains(&Event::EnemyActed {
            enemy: 1,
            mv: EnemyMove::MireCrush
        }));
        assert!(hp - c.player.hp >= 24);
        // And it is not the next turn's move.
        assert_ne!(c.enemies[1].intent, EnemyMove::MireCrush);
    }

    #[test]
    fn the_crush_drains_strength_and_you_can_end_up_below_zero() {
        let mut c = boss_fight();
        c.enemies[1].intent = EnemyMove::MireCrush;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.statuses.get(Status::Strength), -1);
        set_hand(&mut c, &[CardId::Cut]);
        c.enemies[0].hp = 99;
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, 99 - 5);
    }

    #[test]
    fn her_ordinary_moves_do_not_drain_strength() {
        for mv in [
            EnemyMove::MireLash,
            EnemyMove::MireFrenzy,
            EnemyMove::MireSummon,
        ] {
            let mut c = boss_fight();
            c.enemies[1].intent = mv;
            c.apply(Action::EndTurn).unwrap();
            assert_eq!(c.player.statuses.get(Status::Strength), 0, "{mv:?}");
        }
    }

    #[test]
    fn the_marsh_crawlers_spit_poisons_you() {
        let mut c = fight(&[EnemyKind::MarshCrawler, LEECH]);
        c.enemies[0].intent = EnemyMove::CrawlerSpit;
        c.enemies[1].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        // 2 Poison, then it ticks at the start of your turn: 2 damage, down to 1.
        assert_eq!(c.player.statuses.get(Status::Poison), 1);
        assert_eq!(c.player.hp, 80 - 2 - 2);
    }

    #[test]
    fn the_candle_wraith_shields_and_frails_you() {
        let mut c = fight(&[EnemyKind::CandleWraith, LEECH]);
        c.enemies[0].intent = EnemyMove::WraithHex;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.statuses.get(Status::Frail), 1);
        assert_eq!(c.enemies[0].block, 4);
        let i = c.intent_for(0, EnemyMove::WraithRake);
        assert_eq!(i.attack, Some((3, 2)));
    }

    #[test]
    fn the_tallow_brute_cleaves_twice_then_roars() {
        let mut rng = Seed::from_bits(1).stream(Stream::Encounters);
        let ctx = |turns| AiCtx {
            turns,
            ..AiCtx::default()
        };
        let moves: Vec<EnemyMove> = (1..=6)
            .map(|t| EnemyKind::TallowBrute.next_move(EnemyMove::BruteCleave, &ctx(t), &mut rng))
            .collect();
        use EnemyMove::*;
        assert_eq!(
            moves,
            vec![
                BruteCleave,
                BruteRoar,
                BruteCleave,
                BruteCleave,
                BruteRoar,
                BruteCleave
            ]
        );
    }

    #[test]
    fn the_hexed_stag_follows_its_telegraphed_cycle() {
        let mut rng = Seed::from_bits(1).stream(Stream::Encounters);
        use EnemyMove::*;
        assert_eq!(EnemyKind::HexedStag.first_move(&mut rng), StagBellow);
        let mut prev = StagBellow;
        let mut seen = vec![prev];
        for turns in 1..=6u32 {
            let ctx = AiCtx {
                turns,
                ..AiCtx::default()
            };
            prev = EnemyKind::HexedStag.next_move(prev, &ctx, &mut rng);
            seen.push(prev);
        }
        assert_eq!(
            seen,
            vec![
                StagBellow, StagGore, StagCharge, StagBellow, StagGore, StagCharge, StagBellow
            ]
        );
    }

    #[test]
    fn intents_describe_the_new_moves() {
        let mut c = fight(&[EnemyKind::GutterRat]);
        c.enemies[0].intent = EnemyMove::RatSteal;
        let i = c.intent(0);
        assert!(i.steal && i.attack.is_some());
        let mut c = fight(&[EnemyKind::CinderMoth]);
        c.enemies[0].intent = EnemyMove::MothDust;
        assert!(c.intent(0).debuff);
        let mut c = boss_fight();
        c.enemies[1].intent = EnemyMove::MireSummon;
        let i = c.intent(1);
        assert!(i.summon && i.block);
    }

    #[test]
    fn every_group_survives_random_play_and_conserves_cards() {
        let mut deck: Vec<CardId> = haunter_starter_deck();
        deck.extend(CardId::REWARD_POOL);
        for enc in EncounterId::ALL {
            for n in 0..6u64 {
                let mut c = Combat::new(
                    Seed::from_bits(n * 17 + 3),
                    0,
                    &deck,
                    400,
                    400,
                    enc.enemies(),
                );
                let slots = c.enemies.len();
                let mut created =
                    count_events(&c.take_events(), |e| matches!(e, Event::CardAdded { .. }));
                let mut rng = Xorshift(0xDEAD_BEEF_CAFE_F00D ^ (n + 1) ^ ((enc as u64) << 20));
                for _ in 0..300 {
                    if c.is_over() {
                        break;
                    }
                    let action = match c.phase {
                        Phase::Discarding { .. } => Action::Discard {
                            hand_index: rng.below(c.hand.len() as u64) as usize,
                        },
                        _ => {
                            let playable: Vec<usize> =
                                (0..c.hand.len()).filter(|&i| c.can_play(i)).collect();
                            if playable.is_empty() || rng.below(6) == 0 {
                                Action::EndTurn
                            } else {
                                let living = c.living_enemies();
                                Action::PlayCard {
                                    hand_index: playable[rng.below(playable.len() as u64) as usize],
                                    target: Some(living[rng.below(living.len() as u64) as usize]),
                                }
                            }
                        }
                    };
                    let events = c
                        .apply(action)
                        .unwrap_or_else(|e| panic!("{enc:?} seed {n}: {action:?}: {e:?}"));
                    created += count_events(&events, |e| matches!(e, Event::CardAdded { .. }));
                    let held = c.enemies.iter().filter(|e| e.stolen.is_some()).count();
                    let total = c.hand.len()
                        + c.draw.len()
                        + c.discard.len()
                        + c.exhaust.len()
                        + c.in_play.len()
                        + held;
                    assert_eq!(total, deck.len() + created, "{enc:?} seed {n}: cards lost");
                    assert!(
                        (slots..=MAX_ENEMIES).contains(&c.enemies.len()),
                        "{enc:?}: the field only grows by splitting, never past the limit"
                    );
                    if c.phase == Phase::Won {
                        assert!(c.enemies.iter().all(|e| !e.is_alive()));
                    }
                }
            }
        }
    }
}
