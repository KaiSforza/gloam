//! Relics: permanent passive items carried for the rest of a run.
//!
//! Combat relics are applied inside [`crate::combat::Combat`]; run-level
//! relics (healing after a fight, max HP on pickup) are applied by
//! [`crate::run::Run`].

use crate::seed::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity {
    Starter,
    Common,
    Uncommon,
    Rare,
    Boss,
}

impl Rarity {
    /// Relative chance of this rarity when an elite drops a relic.
    /// Starter and boss relics never drop from elites.
    pub fn elite_weight(self) -> u32 {
        match self {
            Rarity::Common => 50,
            Rarity::Uncommon => 33,
            Rarity::Rare => 17,
            Rarity::Starter | Rarity::Boss => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RelicId {
    /// Starter. First turn of each combat: draw 2 extra cards.
    PaleWick,
    /// Start of combat: gain 1 Strength.
    RustedSpur,
    /// Start of each of your turns: gain 2 Block.
    MourningVeil,
    /// Whenever you apply Poison to an enemy, apply 1 extra.
    AdderFang,
    /// After winning a fight: heal 4 HP.
    MarrowBead,
    /// On pickup: gain 7 max HP.
    Heartwood,
}

impl RelicId {
    pub const ALL: [RelicId; 6] = [
        RelicId::PaleWick,
        RelicId::RustedSpur,
        RelicId::MourningVeil,
        RelicId::AdderFang,
        RelicId::MarrowBead,
        RelicId::Heartwood,
    ];

    /// Relics that can drop or be offered (neither starter nor boss).
    pub const OFFERABLE: [RelicId; 5] = [
        RelicId::RustedSpur,
        RelicId::MourningVeil,
        RelicId::AdderFang,
        RelicId::MarrowBead,
        RelicId::Heartwood,
    ];

    pub fn rarity(self) -> Rarity {
        match self {
            RelicId::PaleWick => Rarity::Starter,
            RelicId::MarrowBead | RelicId::MourningVeil | RelicId::Heartwood => Rarity::Common,
            RelicId::RustedSpur | RelicId::AdderFang => Rarity::Uncommon,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            RelicId::PaleWick => "Pale Wick",
            RelicId::RustedSpur => "Rusted Spur",
            RelicId::MourningVeil => "Mourning Veil",
            RelicId::AdderFang => "Adder Fang",
            RelicId::MarrowBead => "Marrow Bead",
            RelicId::Heartwood => "Heartwood",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            RelicId::PaleWick => "On the first turn of each combat, draw 2 extra cards.",
            RelicId::RustedSpur => "At the start of each combat, gain 1 Strength.",
            RelicId::MourningVeil => "At the start of each of your turns, gain 2 Block.",
            RelicId::AdderFang => "Whenever you apply Poison to an enemy, apply 1 more.",
            RelicId::MarrowBead => "After winning a fight, heal 4 HP.",
            RelicId::Heartwood => "Upon pickup, gain 7 max HP.",
        }
    }
}

/// Pick a rarity from `available`, weighted by [`Rarity::elite_weight`].
/// Rarities with zero weight are never picked. `None` if nothing is eligible.
pub fn pick_rarity(available: &[Rarity], rng: &mut Rng) -> Option<Rarity> {
    let total: u32 = available.iter().map(|r| r.elite_weight()).sum();
    if total == 0 {
        return None;
    }
    let mut roll = rng.below(total);
    for &r in available {
        let w = r.elite_weight();
        if roll < w {
            return Some(r);
        }
        roll -= w;
    }
    None
}

/// A random relic for an elite to drop: never a starter or boss relic, never
/// one already owned. Rarity is weighted; rarities with nothing left to give
/// are skipped. `None` if the player owns everything eligible.
pub fn roll_elite_relic(owned: &[RelicId], rng: &mut Rng) -> Option<RelicId> {
    let candidates: Vec<RelicId> = RelicId::OFFERABLE
        .iter()
        .copied()
        .filter(|r| !owned.contains(r))
        .collect();
    let mut rarities: Vec<Rarity> = Vec::new();
    for r in &candidates {
        if !rarities.contains(&r.rarity()) {
            rarities.push(r.rarity());
        }
    }
    let rarity = pick_rarity(&rarities, rng)?;
    let of_rarity: Vec<RelicId> = candidates
        .into_iter()
        .filter(|r| r.rarity() == rarity)
        .collect();
    rng.pick(&of_rarity).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    fn rng() -> Rng {
        Seed::from_bits(3).stream(Stream::Rewards)
    }

    #[test]
    fn offerable_is_neither_starter_nor_boss() {
        for r in RelicId::ALL {
            let expected = !matches!(r.rarity(), Rarity::Starter | Rarity::Boss);
            assert_eq!(RelicId::OFFERABLE.contains(&r), expected, "{r:?}");
        }
    }

    #[test]
    fn rarity_weights_hold_up() {
        let all = [Rarity::Common, Rarity::Uncommon, Rarity::Rare];
        let mut rng = rng();
        let mut counts = [0u32; 3];
        for _ in 0..10_000 {
            match pick_rarity(&all, &mut rng).unwrap() {
                Rarity::Common => counts[0] += 1,
                Rarity::Uncommon => counts[1] += 1,
                Rarity::Rare => counts[2] += 1,
                other => panic!("{other:?}"),
            }
        }
        // Expected 5000 / 3300 / 1700; allow generous slack.
        assert!((4700..5300).contains(&counts[0]), "{counts:?}");
        assert!((3000..3600).contains(&counts[1]), "{counts:?}");
        assert!((1450..1950).contains(&counts[2]), "{counts:?}");
    }

    #[test]
    fn absent_rarities_are_never_picked() {
        let mut rng = rng();
        for _ in 0..500 {
            let r = pick_rarity(&[Rarity::Uncommon, Rarity::Rare], &mut rng).unwrap();
            assert_ne!(r, Rarity::Common);
        }
        assert_eq!(pick_rarity(&[], &mut rng), None);
        assert_eq!(
            pick_rarity(&[Rarity::Boss, Rarity::Starter], &mut rng),
            None
        );
    }

    #[test]
    fn elite_relic_is_never_starter_boss_or_owned() {
        let mut rng = rng();
        let owned = [RelicId::PaleWick, RelicId::Heartwood];
        for _ in 0..300 {
            let r = roll_elite_relic(&owned, &mut rng).unwrap();
            assert!(!owned.contains(&r));
            assert!(RelicId::OFFERABLE.contains(&r));
        }
    }

    #[test]
    fn elite_relic_falls_back_when_a_rarity_is_exhausted() {
        // Own every common relic: only uncommon ones can drop.
        let owned: Vec<RelicId> = RelicId::ALL
            .into_iter()
            .filter(|r| r.rarity() == Rarity::Common)
            .collect();
        let mut rng = rng();
        for _ in 0..100 {
            let r = roll_elite_relic(&owned, &mut rng).unwrap();
            assert_eq!(r.rarity(), Rarity::Uncommon);
        }
    }

    #[test]
    fn elite_relic_none_when_everything_owned() {
        assert_eq!(roll_elite_relic(&RelicId::ALL, &mut rng()), None);
    }

    #[test]
    fn every_relic_has_text() {
        for r in RelicId::ALL {
            assert!(!r.name().is_empty() && !r.description().is_empty());
        }
    }
}
