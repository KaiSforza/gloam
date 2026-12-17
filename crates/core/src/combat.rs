//! The combat state machine.
//!
//! Drive it with [`Combat::apply`]; each call returns the [`Event`]s that
//! happened. All randomness comes from the two RNG streams it owns.

use crate::card::{Card, CardDef, CardId, CardTarget, Effect};
use crate::enemy::{Enemy, EnemyKind, EnemyMove, MoveAction};
use crate::event::{Combatant, Event};
use crate::relic::RelicId;
use crate::seed::{Rng, Seed, Stream};
use crate::status::{Status, Statuses};
use std::mem;

pub const HAND_SIZE: u32 = 5;
pub const MAX_HAND: usize = 10;
pub const ENERGY_PER_TURN: i32 = 3;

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
}

/// What an enemy is about to do, with damage already adjusted for statuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Intent {
    /// (damage per hit, number of hits)
    pub attack: Option<(i32, u32)>,
    pub block: bool,
    pub debuff: bool,
    pub buff: bool,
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
    pub phase: Phase,
    pub turn: u32,
    pub relics: Vec<RelicId>,
    rng_shuffle: Rng,
    rng_ai: Rng,
    pending_discard: u32,
    events: Vec<Event>,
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
    pub fn new(
        seed: Seed,
        fight_index: u32,
        deck: &[CardId],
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
    pub fn with_relics(
        seed: Seed,
        fight_index: u32,
        deck: &[CardId],
        player_hp: i32,
        player_max_hp: i32,
        enemies: &[EnemyKind],
        relics: &[RelicId],
    ) -> Combat {
        let mut rng_shuffle = seed.stream_n(Stream::Combat, fight_index);
        let mut rng_ai = seed.stream_n(Stream::EnemyAi, fight_index);
        let mut rng_setup = seed.stream_n(Stream::Encounters, fight_index);

        let mut draw: Vec<Card> = deck
            .iter()
            .enumerate()
            .map(|(i, &id)| Card { uid: i as u32, id })
            .collect();
        rng_shuffle.shuffle(&mut draw);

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
            phase: Phase::PlayerTurn,
            turn: 0,
            relics: relics.to_vec(),
            rng_shuffle,
            rng_ai,
            pending_discard: 0,
            events: Vec::new(),
        };
        if c.has_relic(RelicId::RustedSpur) {
            c.relic_triggered(RelicId::RustedSpur);
            c.apply_status(Combatant::Player, Status::Strength, 1);
        }
        c.start_player_turn();
        c
    }

    pub fn has_relic(&self, relic: RelicId) -> bool {
        self.relics.contains(&relic)
    }

    fn relic_triggered(&mut self, relic: RelicId) {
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
        self.hand.get(hand_index).map(|c| c.id.def())
    }

    pub fn can_play(&self, hand_index: usize) -> bool {
        self.phase == Phase::PlayerTurn
            && self
                .card_def(hand_index)
                .is_some_and(|d| d.cost <= self.player.energy)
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
        let e = &self.enemies[enemy];
        let mut intent = Intent {
            attack: None,
            block: false,
            debuff: false,
            buff: false,
        };
        for a in e.intent.actions() {
            match a {
                MoveAction::Attack { damage, hits } => {
                    let d = calc_attack(damage, &e.statuses, &self.player.statuses);
                    intent.attack = Some((d, hits));
                }
                MoveAction::Block(_) => intent.block = true,
                MoveAction::Debuff { .. } => intent.debuff = true,
                MoveAction::Buff { .. } => intent.buff = true,
            }
        }
        intent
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
        let def = card.id.def();
        if def.cost > self.player.energy {
            return Err(ActionError::NotEnoughEnergy);
        }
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
        self.player.energy -= def.cost;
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

        for effect in &def.effects {
            self.resolve_effect(*effect, &targets);
        }

        if def.exhaust {
            self.exhaust.push(card);
            self.events.push(Event::CardExhausted { card });
        } else {
            self.discard.push(card);
        }

        if self.check_end() {
            self.pending_discard = 0;
        } else {
            self.begin_discard();
        }
        Ok(())
    }

    fn discard_choice(&mut self, idx: usize) -> Result<(), ActionError> {
        let Phase::Discarding { count } = self.phase else {
            return Err(ActionError::WrongPhase);
        };
        if idx >= self.hand.len() {
            return Err(ActionError::BadHandIndex);
        }
        let card = self.hand.remove(idx);
        self.discard.push(card);
        self.events.push(Event::CardDiscarded { card });
        self.phase = if count <= 1 || self.hand.is_empty() {
            Phase::PlayerTurn
        } else {
            Phase::Discarding { count: count - 1 }
        };
        Ok(())
    }

    fn begin_discard(&mut self) {
        let n = mem::take(&mut self.pending_discard);
        if n == 0 || self.hand.is_empty() {
            return;
        }
        if self.hand.len() as u32 <= n {
            for card in mem::take(&mut self.hand) {
                self.discard.push(card);
                self.events.push(Event::CardDiscarded { card });
            }
        } else {
            self.phase = Phase::Discarding { count: n };
        }
    }

    fn end_turn(&mut self) -> Result<(), ActionError> {
        if self.phase != Phase::PlayerTurn {
            return Err(ActionError::WrongPhase);
        }
        for card in mem::take(&mut self.hand) {
            self.discard.push(card);
            self.events.push(Event::CardDiscarded { card });
        }
        self.decay(Combatant::Player);

        for i in 0..self.enemies.len() {
            if !self.enemies[i].is_alive() {
                continue;
            }
            self.enemies[i].block = 0;
            self.tick_poison(Combatant::Enemy(i));
            if self.check_end() {
                return Ok(());
            }
            if !self.enemies[i].is_alive() {
                continue;
            }
            self.enemy_act(i);
            if self.check_end() {
                return Ok(());
            }
            self.decay(Combatant::Enemy(i));
            let e = &self.enemies[i];
            let next = e.kind.next_move(e.intent, &mut self.rng_ai);
            self.enemies[i].intent = next;
            self.events.push(Event::EnemyIntent { enemy: i, mv: next });
        }

        self.start_player_turn();
        Ok(())
    }

    // ---- turn flow ------------------------------------------------------

    fn start_player_turn(&mut self) {
        self.turn += 1;
        self.events.push(Event::TurnStarted { turn: self.turn });
        self.player.block = 0;
        self.player.energy = ENERGY_PER_TURN;
        self.events.push(Event::EnergyChanged {
            energy: self.player.energy,
        });
        self.tick_poison(Combatant::Player);
        if self.check_end() {
            return;
        }
        if self.has_relic(RelicId::MourningVeil) {
            self.relic_triggered(RelicId::MourningVeil);
            self.gain_block(Combatant::Player, 2);
        }
        let mut draw = HAND_SIZE;
        if self.turn == 1 && self.has_relic(RelicId::PaleWick) {
            self.relic_triggered(RelicId::PaleWick);
            draw += 2;
        }
        self.draw_cards(draw);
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
                        let d =
                            calc_attack(amount, &self.player.statuses, &self.enemies[t].statuses);
                        self.hit(Combatant::Enemy(t), d, false);
                    }
                }
            }
            Effect::Block(n) => self.gain_block(Combatant::Player, n),
            Effect::Apply { status, amount } => {
                let mut amount = amount;
                if status == Status::Poison
                    && !targets.is_empty()
                    && self.has_relic(RelicId::AdderFang)
                {
                    self.relic_triggered(RelicId::AdderFang);
                    amount += 1;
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
            Effect::Energy(n) => {
                self.player.energy += n;
                self.events.push(Event::EnergyChanged {
                    energy: self.player.energy,
                });
            }
            Effect::Discard(n) => self.pending_discard += n,
        }
    }

    fn draw_cards(&mut self, n: u32) {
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
    fn hit(&mut self, target: Combatant, amount: i32, unblockable: bool) {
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
        if hp_left == 0 {
            if let Combatant::Enemy(enemy) = target {
                self.events.push(Event::EnemyDied { enemy });
            }
        }
    }

    fn gain_block(&mut self, who: Combatant, base: i32) {
        let amount = calc_block(base, self.statuses(who));
        let (_, block, _) = self.parts(who);
        *block += amount;
        self.events.push(Event::BlockGained { who, amount });
    }

    fn apply_status(&mut self, who: Combatant, status: Status, delta: i32) {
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

    /// Settle win/loss. Returns true if combat is over.
    fn check_end(&mut self) -> bool {
        if self.is_over() {
            return true;
        }
        if self.player.hp <= 0 {
            self.phase = Phase::Lost;
            self.events.push(Event::Defeat);
            true
        } else if self.enemies.iter().all(|e| !e.is_alive()) {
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
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::CardExhausted { .. })));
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
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::EnemyActed { enemy: 0, .. })));
    }

    #[test]
    fn enemy_picks_a_new_intent_each_turn() {
        let mut c = fight(&[LEECH]);
        let events = c.apply(Action::EndTurn).unwrap();
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::EnemyIntent { enemy: 0, .. })));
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
}
