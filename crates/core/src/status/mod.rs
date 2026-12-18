//! Status effects (buffs and debuffs) carried by the player and enemies.

use crate::card::CardDef;
use crate::combat::Combat;
use std::collections::BTreeMap;

mod dexterity;
mod fangs;
mod frail;
mod miasma;
mod murk;
mod open_the_flue;
mod poison;
#[cfg(test)]
mod probe;
mod ritual;
mod spite;
mod strength;
mod stunned;
mod thorns;
mod vulnerable;
mod weak;
mod wick_trimmer;

/// A colour for an icon, named for what it means; each front end picks its own shade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Attack,
    Good,
    Bad,
    Block,
    Gold,
    Power,
    Dim,
}

/// Everything a status is. Each is a unit struct in its own file under `status/`;
/// [`Status::spec`] finds it. How a status changes the numbers (Weak's 25%, Poison's tick)
/// is still done by the combat engine; this holds what it is called, how it reads, how it
/// is drawn and what kind it is.
///
/// To add one: write its file, add a [`Status`] variant, and list it in [`Status::ALL`] and
/// [`Status::spec`].
pub trait StatusSpec: Send + Sync {
    fn status(&self) -> Status;
    fn name(&self) -> &'static str;
    /// What it does, in general (no numbers).
    fn explain(&self) -> &'static str;
    /// What it does at `n` stacks.
    fn describe(&self, _n: i32) -> String {
        self.explain().to_string()
    }
    /// A Nerd Font glyph, distinct from every other status's.
    fn glyph(&self) -> char;
    fn tone(&self) -> Tone;
    /// Drawn greyed out with a cross over it, for things that are taken away (Weak, Frail).
    fn broken(&self) -> bool {
        false
    }
    fn is_debuff(&self) -> bool {
        false
    }
    /// Duration statuses lose one stack at the end of their owner's turn.
    fn decays(&self) -> bool {
        false
    }
    /// Statuses that exist to be triggered by the combat engine, not read by damage and
    /// block math.
    fn is_power(&self) -> bool {
        false
    }
    /// How much cheaper (negative) or dearer a card is for each of these. Costs never
    /// drop below 0.
    fn cost_modifier(&self, _stacks: i32, _card: &CardDef) -> i32 {
        0
    }
    /// Each turn, once the new hand has been drawn.
    fn on_hand_drawn(&self, _c: &mut Combat, _stacks: i32) {}
}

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
    // ---- Powers: permanent effects the player gets from Power cards. ----
    /// At the start of your turn, apply this much Poison to ALL enemies.
    Miasma,
    /// At the end of your turn, gain this much Block.
    Murk,
    /// Whenever you play an Attack, apply this much Poison to its target(s).
    Fangs,
    /// Whenever you discard a card, deal this much damage to ALL enemies.
    Spite,
    /// Your Attacks cost this much less.
    WickTrimmer,
    /// At the start of your turn, this many random cards in hand cost 1 less.
    OpenTheFlue,
    // ---- Enemy-only statuses. ----
    /// Whenever the player attacks this creature, the player takes this much
    /// damage (once per hit, ignoring Block).
    Thorns,
    /// At the end of its turn, gains this much Strength.
    Ritual,
    /// Skips its next turn. Whatever just appeared starts this way.
    Stunned,
    /// A test status: not in any list.
    #[cfg(test)]
    ProbeHush,
}

impl Status {
    pub const ALL: [Status; 15] = [
        Status::Strength,
        Status::Dexterity,
        Status::Weak,
        Status::Vulnerable,
        Status::Frail,
        Status::Poison,
        Status::Miasma,
        Status::Murk,
        Status::Fangs,
        Status::Spite,
        Status::WickTrimmer,
        Status::OpenTheFlue,
        Status::Thorns,
        Status::Ritual,
        Status::Stunned,
    ];

    /// The status itself.
    pub fn spec(self) -> &'static dyn StatusSpec {
        match self {
            Status::Strength => &strength::Strength,
            Status::Dexterity => &dexterity::Dexterity,
            Status::Weak => &weak::Weak,
            Status::Vulnerable => &vulnerable::Vulnerable,
            Status::Frail => &frail::Frail,
            Status::Poison => &poison::Poison,
            Status::Miasma => &miasma::Miasma,
            Status::Murk => &murk::Murk,
            Status::Fangs => &fangs::Fangs,
            Status::Spite => &spite::Spite,
            Status::WickTrimmer => &wick_trimmer::WickTrimmer,
            Status::OpenTheFlue => &open_the_flue::OpenTheFlue,
            Status::Thorns => &thorns::Thorns,
            Status::Ritual => &ritual::Ritual,
            Status::Stunned => &stunned::Stunned,
            #[cfg(test)]
            Status::ProbeHush => &probe::ProbeHush,
        }
    }

    pub fn name(self) -> &'static str {
        self.spec().name()
    }

    /// What it does, in general.
    pub fn explain(self) -> &'static str {
        self.spec().explain()
    }

    /// What it does at `n` stacks.
    pub fn describe(self, n: i32) -> String {
        self.spec().describe(n)
    }

    /// Statuses that exist to be triggered by the combat engine, not read by
    /// damage and block math.
    pub fn is_power(self) -> bool {
        self.spec().is_power()
    }

    /// What a power does at `n` stacks, for card text.
    pub fn power_text(self, n: i32) -> String {
        self.describe(n)
    }

    pub fn is_debuff(self) -> bool {
        self.spec().is_debuff()
    }

    /// Duration statuses lose one stack at the end of their owner's turn.
    pub fn decays(self) -> bool {
        self.spec().decays()
    }

    pub fn glyph(self) -> char {
        self.spec().glyph()
    }

    pub fn tone(self) -> Tone {
        self.spec().tone()
    }

    pub fn broken(self) -> bool {
        self.spec().broken()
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
    fn every_status_resolves_to_its_own_spec_and_glyph() {
        let mut glyphs = std::collections::HashSet::new();
        for s in Status::ALL {
            assert_eq!(s.spec().status(), s);
            // Weak is Strength's gavel and Frail is Dexterity's shield, crossed out.
            assert!(glyphs.insert((s.glyph(), s.broken())), "{s:?}");
            assert!(!s.explain().is_empty() && !s.name().is_empty(), "{s:?}");
        }
    }

    #[test]
    fn add_and_remove_at_zero() {
        let mut s = Statuses::default();
        assert_eq!(s.add(Status::Poison, 3), 3);
        assert_eq!(s.add(Status::Poison, -1), 2);
        assert_eq!(s.add(Status::Poison, -2), 0);
        assert_eq!(s.iter().count(), 0);
    }

    #[test]
    fn powers_are_buffs_that_never_decay() {
        for s in [Status::Miasma, Status::Murk, Status::Fangs, Status::Spite] {
            assert!(s.is_power());
            assert!(!s.is_debuff() && !s.decays(), "{s:?}");
            assert!(s.power_text(2).contains('2'), "{s:?}");
        }
        for s in [
            Status::Strength,
            Status::Dexterity,
            Status::Weak,
            Status::Vulnerable,
            Status::Frail,
            Status::Poison,
        ] {
            assert!(!s.is_power(), "{s:?}");
        }
    }

    #[test]
    fn negative_stacks_are_kept() {
        let mut s = Statuses::default();
        s.add(Status::Strength, -2);
        assert_eq!(s.get(Status::Strength), -2);
    }
}
