use super::{Combat, calc_attack};
use crate::card::{CardDef, Effect};
use crate::event::{Combatant, Event};
use crate::status::Status;

/// A Mush that comes back mid-fight (after he died) is at least this big.
const MIN_REPLANT_HP: i32 = 3;

/// Deep Roots leaves Mush at this many HP.
const DEEP_ROOTS_HP: i32 = 3;

/// The Witch's companion. Mush only exists for the current combat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mush {
    pub hp: i32,
    pub max_hp: i32,
    hurt_by_attack: bool,
}

impl Combat {
    pub fn mush(&self) -> Option<Mush> {
        self.mush.filter(|mush| mush.hp > 0)
    }

    fn report_mush_change(&mut self, before: Option<Mush>) {
        let after = self.mush();
        if before != after {
            self.events.push(Event::MushChanged { before, after });
        }
    }

    pub(crate) fn plant_mush(&mut self, hp: i32) {
        if self.mush.is_some() || hp <= 0 {
            return;
        }
        let hp = if self.turn == 0 {
            hp
        } else {
            self.relics
                .iter()
                .fold(hp, |hp, id| id.def().mush_replant_hp(hp))
                .max(MIN_REPLANT_HP)
        };
        self.mush = Some(Mush {
            hp,
            max_hp: hp,
            hurt_by_attack: false,
        });
        self.report_mush_change(None);
        self.each_relic(|r, c| r.on_mush_planted(c));
    }

    pub(crate) fn grow_mush(&mut self, amount: i32) {
        let before = self.mush;
        if let Some(mush) = &mut self.mush {
            mush.hp += amount;
            mush.max_hp += amount;
            self.report_mush_change(before);
        } else {
            self.plant_mush(amount);
        }
    }

    pub(crate) fn heal_mush(&mut self, amount: i32, from_card: bool) {
        let before = self.mush;
        let Some(mush) = &mut self.mush else { return };
        let healed = amount.min(mush.max_hp - mush.hp);
        mush.hp += healed;
        self.report_mush_change(before);
        if from_card {
            if amount > healed {
                self.each_relic(|r, c| r.on_mush_overheal(c, amount - healed));
            }
            if healed > 0 {
                self.spore_all_from_power(Status::RingOfRot);
            }
        }
    }

    /// Mush takes `amount` damage that no enemy dealt (Wildfire Incense). He can die of it.
    pub(crate) fn hurt_mush(&mut self, amount: i32) {
        let before = self.mush;
        let Some(mush) = &mut self.mush else { return };
        let loss = mush.hp.min(amount);
        mush.hp -= loss;
        mush.hurt_by_attack |= loss > 0;
        let mut killed = mush.hp == 0;
        if killed && self.deep_roots_saves() {
            killed = false;
        }
        self.report_mush_change(before);
        if killed {
            self.mush = None;
            self.each_relic(|r, c| r.on_mush_killed(c));
        }
    }

    /// Deep Roots: a killing blow leaves Mush at 3 HP instead, once. True if it saved him.
    fn deep_roots_saves(&mut self) -> bool {
        if self.player.statuses.get(Status::DeepRoots) == 0 {
            return false;
        }
        let Some(mush) = &mut self.mush else {
            return false;
        };
        mush.hp = DEEP_ROOTS_HP;
        mush.max_hp = mush.max_hp.max(DEEP_ROOTS_HP);
        self.events.push(Event::PowerTriggered {
            status: Status::DeepRoots,
        });
        self.apply_status(Combatant::Player, Status::DeepRoots, -1);
        true
    }

    pub(crate) fn mush_hurt_last_turn(&self) -> bool {
        self.mush.is_some_and(|mush| mush.hurt_by_attack)
    }

    pub(super) fn reset_mush_hurt(&mut self) {
        if let Some(mush) = &mut self.mush {
            mush.hurt_by_attack = false;
        }
    }

    pub(super) fn remove_mush(&mut self) {
        let before = self.mush.take();
        self.report_mush_change(before);
    }

    /// One attack hit from `enemy`, then your Thorns bite it back (blocked or not).
    pub(super) fn enemy_attack_hit(&mut self, enemy: usize, amount: i32) {
        self.in_enemy_hit = true;
        self.resolve_enemy_hit(enemy, amount);
        self.in_enemy_hit = false;
        let thorns = self.player.statuses.get(Status::Thorns);
        if thorns > 0 && self.enemies[enemy].is_alive() {
            self.events.push(Event::PowerTriggered {
                status: Status::Thorns,
            });
            self.hit(Combatant::Enemy(enemy), thorns, false);
        }
    }

    /// Block soaks an attack first, then Mush, then you.
    fn resolve_enemy_hit(&mut self, enemy: usize, amount: i32) {
        if self.mush.is_none() {
            self.hit(Combatant::Player, amount, false);
            return;
        }
        let blocked = self.player.block.min(amount);
        if blocked == amount {
            self.hit(Combatant::Player, amount, false);
            self.each_relic(|r, c| r.on_mush_blocked_hit(c, enemy));
            return;
        }
        if blocked > 0 {
            self.hit(Combatant::Player, blocked, false);
        }
        // What is left of the hit after your Block (and Pewter Rod) goes to Mush.
        let amount = self.shave_hit(amount - blocked);
        let before = self.mush;
        let Some(mush) = &mut self.mush else { return };
        let hp_loss = mush.hp.min(amount);
        mush.hp -= hp_loss;
        mush.hurt_by_attack |= hp_loss > 0;
        let mut killed = mush.hp == 0;
        if killed && self.deep_roots_saves() {
            killed = false;
        }
        self.report_mush_change(before);
        if hp_loss > 0 {
            self.spore_from_power(Status::HedgeOfGills, &[enemy]);
        }
        if killed {
            self.mush = None;
            let overflow = amount - hp_loss;
            if overflow > 0 {
                self.hit_player_unshaved(overflow);
            }
            self.each_relic(|r, c| r.on_mush_killed(c));
        }
    }

    pub(crate) fn apply_spore(&mut self, enemy: usize, amount: i32) {
        if amount <= 0 || !self.enemies[enemy].is_alive() {
            return;
        }
        let mut amount = amount;
        for relic in self.relics.clone() {
            amount = relic.def().on_apply_spore(self, amount);
        }
        self.apply_status(Combatant::Enemy(enemy), Status::Spore, amount);
    }

    fn spore_from_power(&mut self, status: Status, targets: &[usize]) {
        let stacks = self.player.statuses.get(status);
        if stacks > 0 && !targets.is_empty() {
            self.events.push(Event::PowerTriggered { status });
            for &enemy in targets {
                self.apply_spore(enemy, stacks);
            }
        }
    }

    pub(super) fn spore_all_from_power(&mut self, status: Status) {
        if self.player.statuses.get(status) > 0 {
            self.spore_from_power(status, &self.living_enemies());
        }
    }

    fn mush_damage(
        &self,
        enemy: usize,
        amount: i32,
        hp_multiplier: i32,
        extra: i32,
    ) -> Option<(i32, i32)> {
        let base = amount + self.mush?.hp * hp_multiplier;
        let target = &self.enemies.get(enemy)?.statuses;
        let spore = target.get(Status::Spore);
        Some((
            calc_attack(base + spore + extra, &self.player.statuses, target),
            base,
        ))
    }

    pub(super) fn mush_attack(
        &mut self,
        amount: i32,
        hp_multiplier: i32,
        hits: u32,
        targets: &[usize],
    ) {
        for &enemy in targets {
            for _ in 0..hits {
                if !self.enemies[enemy].is_alive() {
                    break;
                }
                let Some((damage, _)) =
                    self.mush_damage(enemy, amount, hp_multiplier, self.bonus_damage)
                else {
                    return;
                };
                let spore = self.enemies[enemy].statuses.get(Status::Spore);
                self.spend_ward(enemy, damage);
                self.events.push(Event::MushAttacked { enemy });
                let lost = self.hit(Combatant::Enemy(enemy), damage, false);
                if spore > 0 {
                    self.apply_status(Combatant::Enemy(enemy), Status::Spore, spore / 2 - spore);
                }
                self.fangs_bite(enemy, lost);
            }
            self.recoil_on_mush(enemy);
        }
    }

    /// Thorns on a target of Mush's attack bite Mush, once per card and not you. They never
    /// kill him.
    pub(super) fn recoil_on_mush(&mut self, enemy: usize) {
        if !self.enemies[enemy].is_alive() {
            return;
        }
        let mut thorns = self.enemies[enemy].statuses.get(Status::Thorns);
        // Your Block takes the bite first, like it does for an enemy'"'"'s hit.
        let blocked = thorns.min(self.player.block);
        if blocked > 0 && self.mush.is_some() {
            self.hit(Combatant::Player, blocked, false);
            thorns -= blocked;
        }
        let before = self.mush;
        let Some(mush) = &mut self.mush else { return };
        let loss = thorns.min(mush.hp - 1);
        if loss > 0 {
            mush.hp -= loss;
            mush.hurt_by_attack = true;
            self.report_mush_change(before);
        }
    }

    pub fn card_damage_preview(&self, card: &CardDef, enemy: usize) -> Option<(i32, i32, u32)> {
        let target = self.enemies.get(enemy)?;
        for effect in &card.effects {
            if let Effect::MushAttack {
                amount,
                hp_multiplier,
                hits,
            } = *effect
            {
                let (shown, base) = self.mush_damage(enemy, amount, hp_multiplier, 0)?;
                return Some((shown, base, hits));
            }
        }
        card.damage_preview(&self.player.statuses, &target.statuses)
    }
}
