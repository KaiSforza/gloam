//! The combat state machine.
//!
//! Drive it with [`Combat::apply`]; each call returns the [`Event`]s that
//! happened. All randomness comes from the two RNG streams it owns.

use crate::card::{Card, CardDef, CardId, CardKind, CardRef, CardTarget, Effect};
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
    /// Power cards played this fight. They stay out of every pile.
    pub in_play: Vec<Card>,
    pub phase: Phase,
    pub turn: u32,
    pub relics: Vec<RelicId>,
    rng_shuffle: Rng,
    rng_ai: Rng,
    pending_discard: u32,
    /// Whetstone Chip has been used this fight.
    whetstone_used: bool,
    /// Extra damage waiting for the next hit of the card being played.
    bonus_damage: i32,
    /// Cutpurse's Glove has drawn this turn.
    glove_used: bool,
    /// uid for the next card created during the fight.
    next_uid: u32,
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
            in_play: Vec::new(),
            phase: Phase::PlayerTurn,
            turn: 0,
            relics: relics.to_vec(),
            rng_shuffle,
            rng_ai,
            pending_discard: 0,
            whetstone_used: false,
            bonus_damage: 0,
            glove_used: false,
            next_uid,
            events: Vec::new(),
        };
        if c.has_relic(RelicId::RustedSpur) {
            c.relic_triggered(RelicId::RustedSpur);
            c.apply_status(Combatant::Player, Status::Strength, 1);
        }
        if c.has_relic(RelicId::BloodiedBanner) {
            c.relic_triggered(RelicId::BloodiedBanner);
            c.apply_status(Combatant::Player, Status::Strength, 3);
        }
        if c.has_relic(RelicId::ChaliceOfRot) {
            c.relic_triggered(RelicId::ChaliceOfRot);
            for i in 0..c.enemies.len() {
                c.apply_status(Combatant::Enemy(i), Status::Poison, 4);
            }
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
        self.hand.get(hand_index).map(|c| c.def())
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
        let def = card.def();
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

        if def.cost == 0 && !self.glove_used && self.has_relic(RelicId::CutpursesGlove) {
            self.glove_used = true;
            self.relic_triggered(RelicId::CutpursesGlove);
            self.draw_cards(1);
        }
        if def.kind == CardKind::Attack
            && !self.whetstone_used
            && self.has_relic(RelicId::WhetstoneChip)
        {
            self.whetstone_used = true;
            self.relic_triggered(RelicId::WhetstoneChip);
            self.bonus_damage = 4;
        }

        for effect in &def.effects {
            self.resolve_effect(*effect, &targets);
        }
        self.bonus_damage = 0;

        // Fangs: playing an Attack poisons what it hit.
        let fangs = self.player.statuses.get(Status::Fangs);
        if def.kind == CardKind::Attack && fangs > 0 && !self.is_over() {
            let hit_targets: Vec<usize> = targets
                .iter()
                .copied()
                .filter(|&t| self.enemies[t].is_alive())
                .collect();
            if !hit_targets.is_empty() {
                self.events.push(Event::PowerTriggered {
                    status: Status::Fangs,
                });
                for t in hit_targets {
                    self.apply_status(Combatant::Enemy(t), Status::Poison, fangs);
                }
            }
        }

        // Where the card goes: powers stay in play, exhausting cards leave
        // the fight, everything else is discarded (not "discarded" in the
        // sense that triggers discard effects).
        if def.kind == CardKind::Power {
            self.in_play.push(card);
        } else if def.exhaust {
            self.exhaust.push(card);
            self.events.push(Event::CardExhausted { card });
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
        // End of turn: retained cards stay, ethereal ones are exhausted, the
        // rest are discarded. None of this triggers discard effects.
        for card in mem::take(&mut self.hand) {
            let def = card.def();
            if def.retain {
                self.hand.push(card);
            } else if def.ethereal {
                self.exhaust.push(card);
                self.events.push(Event::CardExhausted { card });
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
        self.glove_used = false;
        if !self.has_relic(RelicId::StillwaterPearl) {
            self.player.block = 0;
        }
        self.player.energy = ENERGY_PER_TURN;
        if self.has_relic(RelicId::ObsidianCrown) {
            self.relic_triggered(RelicId::ObsidianCrown);
            self.player.energy += 1;
        }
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
        let miasma = self.player.statuses.get(Status::Miasma);
        if miasma > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Miasma,
            });
            for i in self.living_enemies() {
                self.apply_status(Combatant::Enemy(i), Status::Poison, miasma);
            }
        }
        if self.has_relic(RelicId::OverfullSatchel) {
            self.relic_triggered(RelicId::OverfullSatchel);
            self.hit(Combatant::Player, 3, true);
            if self.check_end() {
                return;
            }
        }
        let mut draw = HAND_SIZE;
        if self.has_relic(RelicId::ObsidianCrown) {
            draw -= 1;
        }
        if self.has_relic(RelicId::OverfullSatchel) {
            draw += 2;
        }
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
                        let extra = mem::take(&mut self.bonus_damage);
                        let d = calc_attack(
                            amount + extra,
                            &self.player.statuses,
                            &self.enemies[t].statuses,
                        );
                        self.hit(Combatant::Enemy(t), d, false);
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
                    let extra = mem::take(&mut self.bonus_damage);
                    let d = calc_attack(
                        base + extra,
                        &self.player.statuses,
                        &self.enemies[t].statuses,
                    );
                    self.hit(Combatant::Enemy(t), d, false);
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
                if self.has_relic(RelicId::QuietBell) {
                    self.relic_triggered(RelicId::QuietBell);
                    self.gain_block(Combatant::Player, 4);
                }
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
                self.spread_poison_from(enemy);
            }
        }
    }

    /// Widow's Comb: a poisoned enemy that dies passes its Poison to the rest.
    fn spread_poison_from(&mut self, dead: usize) {
        let poison = self.enemies[dead].statuses.get(Status::Poison);
        if poison <= 0 || !self.has_relic(RelicId::WidowsComb) {
            return;
        }
        let others: Vec<usize> = self
            .living_enemies()
            .into_iter()
            .filter(|&i| i != dead)
            .collect();
        if others.is_empty() {
            return;
        }
        self.relic_triggered(RelicId::WidowsComb);
        for i in others {
            self.apply_status(Combatant::Enemy(i), Status::Poison, poison);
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
    fn fangs_poisons_what_your_attacks_hit() {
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
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::CardExhausted { card } if card.id == CardId::FleetingCut)));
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
            c.player.energy = 3;
            let def = id.def();
            let target = (def.target == CardTarget::Enemy).then_some(0);
            let r = c.apply(Action::PlayCard {
                hand_index: 0,
                target,
            });
            assert!(r.is_ok(), "{id:?}: {r:?}");
            // Finish any prompt it opened.
            while matches!(c.phase, Phase::Discarding { .. }) {
                c.apply(Action::Discard { hand_index: 0 }).unwrap();
            }
            c.apply(Action::EndTurn).unwrap();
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
    fn whetstone_chip_boosts_one_hit_not_every_target_or_hit() {
        let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH, LEECH]);
        c.enemies[0].hp = 99;
        c.enemies[1].hp = 99;
        set_hand(&mut c, &[CardId::Gale]);
        play(&mut c, 0, None);
        assert_eq!((c.enemies[0].hp, c.enemies[1].hp), (99 - 8, 99 - 4));

        let mut c = fight_relics(&[RelicId::WhetstoneChip], &[LEECH]);
        c.enemies[0].hp = 99;
        set_hand(&mut c, &[CardId::Flurry]);
        play(&mut c, 0, Some(0));
        assert_eq!(c.enemies[0].hp, 99 - (3 + 4 + 3 + 3));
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
    fn overfull_satchel_draws_more_and_hurts_every_turn() {
        let mut c = fight_relics(&[RelicId::OverfullSatchel], &[LEECH]);
        assert_eq!(c.hand.len(), 7);
        assert_eq!(c.player.hp, 77);
        c.enemies[0].intent = EnemyMove::WispFlicker; // harmless
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, 74);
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
    fn the_satchel_ignores_block() {
        let mut c = fight_relics(
            &[RelicId::OverfullSatchel, RelicId::StillwaterPearl],
            &[LEECH],
        );
        c.player.block = 50;
        c.enemies[0].intent = EnemyMove::WispFlicker;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.hp, 74, "the loss skips Block");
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
}
