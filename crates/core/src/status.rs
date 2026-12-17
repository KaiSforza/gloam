//! Status effects (buffs and debuffs) carried by the player and enemies.

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    /// Flat bonus to attack damage. May be negative.
    Strength,
    /// Flat bonus to block gained. May be negative.
    Dexterity,
    /// Deals 25% less attack damage. Duration; decays each turn.
    Weak,
    /// Takes 50% more attack damage. Duration; decays each turn.
    Vulnerable,
    /// Gains 25% less block. Duration; decays each turn.
    Frail,
    /// Lose this much HP (ignoring block) at turn start, then decrease by 1.
    Poison,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Strength => "Strength",
            Status::Dexterity => "Dexterity",
            Status::Weak => "Weak",
            Status::Vulnerable => "Vulnerable",
            Status::Frail => "Frail",
            Status::Poison => "Poison",
        }
    }

    pub fn is_debuff(self) -> bool {
        matches!(
            self,
            Status::Weak | Status::Vulnerable | Status::Frail | Status::Poison
        )
    }

    /// Duration statuses lose one stack at the end of their owner's turn.
    pub fn decays(self) -> bool {
        matches!(self, Status::Weak | Status::Vulnerable | Status::Frail)
    }
}

/// Stack counts per status. A status at zero is removed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Statuses(BTreeMap<Status, i32>);

impl Statuses {
    pub fn get(&self, status: Status) -> i32 {
        self.0.get(&status).copied().unwrap_or(0)
    }

    /// Adds `delta` stacks and returns the new total.
    pub fn add(&mut self, status: Status, delta: i32) -> i32 {
        let total = self.get(status) + delta;
        if total == 0 {
            self.0.remove(&status);
        } else {
            self.0.insert(status, total);
        }
        total
    }

    pub fn iter(&self) -> impl Iterator<Item = (Status, i32)> + '_ {
        self.0.iter().map(|(&s, &n)| (s, n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_remove_at_zero() {
        let mut s = Statuses::default();
        assert_eq!(s.add(Status::Poison, 3), 3);
        assert_eq!(s.add(Status::Poison, -1), 2);
        assert_eq!(s.add(Status::Poison, -2), 0);
        assert_eq!(s.iter().count(), 0);
    }

    #[test]
    fn negative_stacks_are_kept() {
        let mut s = Statuses::default();
        s.add(Status::Strength, -2);
        assert_eq!(s.get(Status::Strength), -2);
    }
}
