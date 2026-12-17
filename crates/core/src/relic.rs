//! Relics: permanent passive items carried for the rest of a run.
//!
//! Combat relics are applied inside [`crate::combat::Combat`]; run-level
//! relics (healing after a fight, max HP on pickup) are applied by
//! [`crate::run::Run`].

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

    /// Relics that can be offered (everything except starters).
    pub const OFFERABLE: [RelicId; 5] = [
        RelicId::RustedSpur,
        RelicId::MourningVeil,
        RelicId::AdderFang,
        RelicId::MarrowBead,
        RelicId::Heartwood,
    ];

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offerable_is_all_but_starters() {
        for r in RelicId::ALL {
            assert_eq!(
                RelicId::OFFERABLE.contains(&r),
                r != RelicId::PaleWick,
                "{r:?}"
            );
        }
    }

    #[test]
    fn every_relic_has_text() {
        for r in RelicId::ALL {
            assert!(!r.name().is_empty() && !r.description().is_empty());
        }
    }
}
