use crate::game::cards::{Card, Effect};
use crate::game::enemy::{Enemy, Intent, MoveAction};
use crate::game::powers::{Power, Powers};
use rand::seq::SliceRandom;
use rand::rngs::StdRng;
use rand::SeedableRng;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Player,
    Enemy,
}

pub struct Combat {
    pub player_hp: i32,
    pub player_max_hp: i32,
    pub player_block: i32,
    pub player_energy: i32,
    pub player_max_energy: i32,
    pub player_powers: Powers,
    pub draw: Vec<Box<dyn Card>>,
    pub hand: Vec<Box<dyn Card>>,
    pub discard: Vec<Box<dyn Card>>,
    pub exhaust: Vec<Box<dyn Card>>,
    pub enemies: Vec<Enemy>,
    pub selected_hand: usize,
    pub target: usize,
    pub pending_card: Option<usize>,
    pub log_scroll: usize,
    pub log: Vec<String>,
    pub phase: Phase,
    pub victory: bool,
    pub defeat: bool,
    rng: StdRng,
}

impl Combat {
    pub fn new(enemies: Vec<Enemy>, deck: Vec<Box<dyn Card>>, player_hp: i32, player_max_hp: i32, seed: u64) -> Self {
        let mut deck = deck;
        let mut rng = StdRng::seed_from_u64(seed);
        deck.shuffle(&mut rng);
        let mut c = Self {
            player_hp,
            player_max_hp,
            player_block: 0,
            player_energy: 3,
            player_max_energy: 3,
            player_powers: Powers::default(),
            draw: deck,
            hand: Vec::new(),
            discard: Vec::new(),
            exhaust: Vec::new(),
            enemies,
            selected_hand: 0,
            target: 0,
            pending_card: None,
            log_scroll: 0,
            log: Vec::new(),
            phase: Phase::Player,
            victory: false,
            defeat: false,
            rng,
        };
        c.draw_cards(5);
        c
    }

    pub fn draw_cards(&mut self, n: usize) {
        for _ in 0..n {
            if self.draw.is_empty() {
                let mut discard = std::mem::take(&mut self.discard);
                discard.shuffle(&mut self.rng);
                self.draw = discard;
            }
            if let Some(card) = self.draw.pop() {
                self.hand.push(card);
            }
        }
    }

    pub fn log(&mut self, msg: impl Into<String>) {
        self.log.push(msg.into());
        if self.log.len() > 8 {
            self.log.remove(0);
        }
    }

    pub fn alive_enemies(&self) -> Vec<usize> {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.is_dead())
            .map(|(i, _)| i)
            .collect()
    }

    pub fn clamp_target(&mut self) {
        let alive = self.alive_enemies();
        if alive.is_empty() {
            return;
        }
        if !alive.contains(&self.target) {
            self.target = alive[0];
        }
    }

    pub fn player_strength(&self) -> i32 {
        self.player_powers.get(Power::Strength)
    }

    pub fn begin_play_card(&mut self, hand_index: usize) -> bool {
        if self.phase != Phase::Player {
            return false;
        }
        if hand_index >= self.hand.len() {
            return false;
        }
        let card = &self.hand[hand_index];
        if card.cost() as i32 > self.player_energy {
            self.log("Not enough energy.");
            return false;
        }
        self.pending_card = Some(hand_index);
        true
    }

    pub fn confirm_pending(&mut self) -> bool {
        let Some(hand_index) = self.pending_card else {
            return false;
        };
        if hand_index >= self.hand.len() {
            self.pending_card = None;
            return false;
        }
        let needs_target = self.hand[hand_index].requires_target();
        if needs_target {
            if self.alive_enemies().is_empty() {
                self.log("No valid target.");
                return false;
            }
            if self.target >= self.enemies.len() || self.enemies[self.target].is_dead() {
                self.clamp_target();
            }
        }
        self.pending_card = None;
        self.play_card(hand_index)
    }

    pub fn cancel_pending(&mut self) {
        if self.pending_card.take().is_some() {
            self.log("Cancelled targeting.");
        }
    }

    pub fn play_card(&mut self, hand_index: usize) -> bool {
        if self.phase != Phase::Player {
            return false;
        }
        if hand_index >= self.hand.len() {
            return false;
        }
        let card = self.hand[hand_index].clone();
        if card.cost() as i32 > self.player_energy {
            self.log("Not enough energy.");
            return false;
        }
        self.clamp_target();
        let dead_before = self.enemies.iter().filter(|e| e.is_dead()).count();
        let _alive_before = self.alive_enemies().len();

        for effect in card.effects() {
            match effect {
                Effect::Damage(n) => {
                    if self.enemies.is_empty() {
                        continue;
                    }
                    self.clamp_target();
                    if self.enemies.is_empty() {
                        continue;
                    }
                    let idx = self.target;
                    let strength = self.player_strength();
                    let weak = self.player_powers.get(Power::Weak) > 0;
                    let enemy_vuln = self.enemies[idx].powers.get(Power::Vulnerable) > 0;
                    let mut dmg = n + strength;
                    if enemy_vuln {
                        dmg = (dmg as f32 * 1.5).floor() as i32;
                    }
                    if weak {
                        dmg = (dmg as f32 * 0.75).floor() as i32;
                    }
                    let applied = self.enemies[idx].take_damage(dmg);
                    let name = self.enemies[idx].name.clone();
                    self.log(format!("{} takes {} damage.", name, applied));
                }
                Effect::DamageAll(n) => {
                    let strength = self.player_strength();
                    let weak = self.player_powers.get(Power::Weak) > 0;
                    let alive: Vec<usize> = self.alive_enemies();
                    for idx in alive {
                        let enemy_vuln = self.enemies[idx].powers.get(Power::Vulnerable) > 0;
                        let mut dmg = n + strength;
                        if enemy_vuln {
                            dmg = (dmg as f32 * 1.5).floor() as i32;
                        }
                        if weak {
                            dmg = (dmg as f32 * 0.75).floor() as i32;
                        }
                        let applied = self.enemies[idx].take_damage(dmg);
                        let name = self.enemies[idx].name.clone();
                        self.log(format!("{} takes {} damage.", name, applied));
                    }
                }
                Effect::DamageEqualsBlock => {
                    if self.enemies.is_empty() {
                        continue;
                    }
                    self.clamp_target();
                    if self.enemies.is_empty() {
                        continue;
                    }
                    let idx = self.target;
                    let strength = self.player_strength();
                    let weak = self.player_powers.get(Power::Weak) > 0;
                    let enemy_vuln = self.enemies[idx].powers.get(Power::Vulnerable) > 0;
                    let mut dmg = self.player_block + strength;
                    if enemy_vuln {
                        dmg = (dmg as f32 * 1.5).floor() as i32;
                    }
                    if weak {
                        dmg = (dmg as f32 * 0.75).floor() as i32;
                    }
                    let applied = self.enemies[idx].take_damage(dmg);
                    let name = self.enemies[idx].name.clone();
                    self.log(format!("{} takes {} damage.", name, applied));
                }
                Effect::Block(n) => {
                    self.player_block += n;
                    self.log(format!("Gained {} Block.", n));
                }
                Effect::Draw(n) => {
                    let n = n as usize;
                    self.draw_cards(n);
                    self.log(format!("Drew {} card(s).", n));
                }
                Effect::Energy(n) => {
                    self.player_energy += n;
                    self.log(format!("Gained {} Energy.", n));
                }
                Effect::LoseHp(n) => {
                    self.player_hp = (self.player_hp - n).max(0);
                    self.log(format!("Lost {} HP.", n));
                }
                Effect::Strength(n) => {
                    self.player_powers.add(Power::Strength, n);
                    self.log(format!("Gained {} Strength.", n));
                }
                Effect::Vulnerable(n) => {
                    if !self.enemies.is_empty() {
                        self.clamp_target();
                        self.enemies[self.target]
                            .powers
                            .add(Power::Vulnerable, n);
                        self.log(format!("Applied {} Vulnerable.", n));
                    }
                }
                Effect::Weak(n) => {
                    if !self.enemies.is_empty() {
                        self.clamp_target();
                        self.enemies[self.target].powers.add(Power::Weak, n);
                        self.log(format!("Applied {} Weak.", n));
                    }
                }
                Effect::Poison(n) => {
                    if !self.enemies.is_empty() {
                        self.clamp_target();
                        self.enemies[self.target].powers.add(Power::Poison, n);
                        self.log(format!("Applied {} Poison.", n));
                    }
                }
            }
        }

        let dead_after = self.enemies.iter().filter(|e| e.is_dead()).count();
        if dead_after > dead_before {
            self.log("Enemy defeated.");
        }
        self.clamp_target();

        self.player_energy -= card.cost() as i32;
        self.hand.remove(hand_index);
        self.discard.push(card);
        self.selected_hand = self.selected_hand.min(self.hand.len().saturating_sub(1));

        self.check_victory_defeat();
        true
    }

    pub fn end_turn(&mut self) {
        if self.phase != Phase::Player {
            return;
        }
        // move hand to discard
        let hand = std::mem::take(&mut self.hand);
        self.discard.extend(hand);
        self.phase = Phase::Enemy;
        self.log("Player ends turn.");

        // enemy turn
        let indices: Vec<usize> = (0..self.enemies.len()).collect();
        for idx in indices {
            if self.enemies[idx].is_dead() {
                continue;
            }
            // block from the previous turn is lost at the start of this enemy's turn
            self.enemies[idx].block = 0;
            let mv = self.enemies[idx].moves[self.enemies[idx].move_index % self.enemies[idx].moves.len()].clone();
            self.enemies[idx].intent = mv.intent.clone();
            match mv.action {
                MoveAction::Attack(dmg) => {
                    let e = &self.enemies[idx];
                    let mut d = dmg + e.powers.get(Power::Strength);
                    let weak = e.powers.get(Power::Weak) > 0;
                    let vuln = self.player_powers.get(Power::Vulnerable) > 0;
                    if weak {
                        d = (d as f32 * 0.75).floor() as i32;
                    }
                    if vuln {
                        d = (d as f32 * 1.5).floor() as i32;
                    }
                    self.player_hp -= (d - self.player_block).max(0);
                    self.player_block = (self.player_block - d).max(0);
                    self.log(format!("{} uses {} for {} damage.", self.enemies[idx].name, mv.name, d));
                }
                MoveAction::AttackTimes(n, dmg) => {
                    let e = &self.enemies[idx];
                    let base = dmg + e.powers.get(Power::Strength);
                    for _ in 0..n {
                        let mut d = base;
                        let weak = e.powers.get(Power::Weak) > 0;
                        let vuln = self.player_powers.get(Power::Vulnerable) > 0;
                        if weak {
                            d = (d as f32 * 0.75).floor() as i32;
                        }
                        if vuln {
                            d = (d as f32 * 1.5).floor() as i32;
                        }
                        self.player_hp -= (d - self.player_block).max(0);
                        self.player_block = (self.player_block - d).max(0);
                    }
                    self.log(format!("{} uses {}.", self.enemies[idx].name, mv.name));
                }
                MoveAction::GainBlock(n) => {
                    self.enemies[idx].block += n;
                    self.log(format!("{} gains {} Block.", self.enemies[idx].name, n));
                }
                MoveAction::GainStrength(n) => {
                    self.enemies[idx].powers.add(Power::Strength, n);
                    self.log(format!("{} gains {} Strength.", self.enemies[idx].name, n));
                }
                MoveAction::ApplyWeak(n) => {
                    self.player_powers.add(Power::Weak, n);
                    self.log(format!("Player gains {} Weak.", n));
                }
                MoveAction::ApplyVulnerable(n) => {
                    self.player_powers.add(Power::Vulnerable, n);
                    self.log(format!("Player gains {} Vulnerable.", n));
                }
            }
            // advance move
            self.enemies[idx].move_index += 1;
            let next_intent = self.enemies[idx]
                .moves
                .get(self.enemies[idx].move_index % self.enemies[idx].moves.len())
                .map(|m| m.intent.clone())
                .unwrap_or(Intent::Unknown);
            self.enemies[idx].intent = next_intent;
        }

        // poison ticks
        for idx in 0..self.enemies.len() {
            if self.enemies[idx].is_dead() {
                continue;
            }
            let p = self.enemies[idx].powers.get(Power::Poison);
            if p > 0 {
                self.enemies[idx].hp -= p;
                self.enemies[idx].powers.add(Power::Poison, -1);
                let name = self.enemies[idx].name.clone();
                self.log(format!("{} takes {} poison.", name, p));
            }
        }
        let pp = self.player_powers.get(Power::Poison);
        if pp > 0 {
            self.player_hp -= pp;
            self.player_powers.add(Power::Poison, -1);
            self.log(format!("Player takes {} poison.", pp));
        }

        // reset enemy block and vulnerable durations
        for e in &mut self.enemies {
            e.powers.remove_one(Power::Vulnerable);
            e.powers.remove_one(Power::Weak);
        }
        self.player_powers.remove_one(Power::Vulnerable);
        self.player_powers.remove_one(Power::Weak);

        // start player turn
        self.phase = Phase::Player;
        self.player_block = 0;
        self.player_energy = self.player_max_energy;
        self.draw_cards(5);
        self.log("Player turn.");

        self.check_victory_defeat();
    }

    pub fn card_base_damage(&self, card: &dyn Card) -> Option<i32> {
        let mut total = 0;
        let mut any = false;
        for e in card.effects() {
            match e {
                Effect::Damage(n) | Effect::DamageAll(n) => {
                    total += n;
                    any = true;
                }
                Effect::DamageEqualsBlock => {
                    total += self.player_block;
                    any = true;
                }
                _ => {}
            }
        }
        if any { Some(total) } else { None }
    }

    pub fn preview_damage(&self, card: &dyn Card, target_index: usize) -> Option<i32> {
        let idx = target_index;
        if idx >= self.enemies.len() || self.enemies[idx].is_dead() {
            return None;
        }
        let enemy_vuln = self.enemies[idx].powers.get(Power::Vulnerable) > 0;
        let strength = self.player_strength();
        let weak = self.player_powers.get(Power::Weak) > 0;
        let mut total = 0;
        let mut any = false;
        for e in card.effects() {
            match e {
                Effect::Damage(n) | Effect::DamageAll(n) => {
                    let mut dmg = n + strength;
                    if enemy_vuln {
                        dmg = (dmg as f32 * 1.5).floor() as i32;
                    }
                    if weak {
                        dmg = (dmg as f32 * 0.75).floor() as i32;
                    }
                    total += dmg;
                    any = true;
                }
                Effect::DamageEqualsBlock => {
                    let mut dmg = self.player_block + strength;
                    if enemy_vuln {
                        dmg = (dmg as f32 * 1.5).floor() as i32;
                    }
                    if weak {
                        dmg = (dmg as f32 * 0.75).floor() as i32;
                    }
                    total += dmg;
                    any = true;
                }
                _ => {}
            }
        }
        if any { Some(total) } else { None }
    }

    pub fn effect_damage_preview(&self, effect: &Effect, target_index: usize) -> Option<(i32, i32)> {
        let enemy_vuln = if target_index < self.enemies.len() && !self.enemies[target_index].is_dead() {
            self.enemies[target_index].powers.get(Power::Vulnerable) > 0
        } else {
            false
        };
        let strength = self.player_strength();
        let weak = self.player_powers.get(Power::Weak) > 0;
        match effect {
            Effect::Damage(n) | Effect::DamageAll(n) => {
                let base = *n;
                let mut actual = base + strength;
                if enemy_vuln {
                    actual = (actual as f32 * 1.5).floor() as i32;
                }
                if weak {
                    actual = (actual as f32 * 0.75).floor() as i32;
                }
                Some((actual, base))
            }
            Effect::DamageEqualsBlock => {
                let base = self.player_block;
                let mut actual = base + strength;
                if enemy_vuln {
                    actual = (actual as f32 * 1.5).floor() as i32;
                }
                if weak {
                    actual = (actual as f32 * 0.75).floor() as i32;
                }
                Some((actual, base))
            }
            _ => None,
        }
    }

    pub fn check_victory_defeat(&mut self) {
        let all_dead = !self.enemies.is_empty() && self.enemies.iter().all(|e| e.is_dead());
        if all_dead && !self.victory {
            self.victory = true;
            self.log("Victory!");
        }
        if self.player_hp <= 0 {
            self.defeat = true;
            self.log("Defeated...");
        }
    }
}

// Powers implements Default via derive in game::powers.