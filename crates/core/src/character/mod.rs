//! Playable characters. Each is a unit struct in its own file that implements
//! [`CharacterSpec`]: its name, energy, starting deck and relic, and portrait live
//! together. [`Character`] is the small key a run carries; [`Character::spec`] finds the
//! struct. Cards and relics are bound to a character with
//! [`crate::card::CardSpec::character`] and [`crate::relic::Relic::character`], or to none,
//! meaning every character can have them.
//!
//! To add one: write its file, add a [`Character`] variant, and list it in
//! [`Character::ALL`] and [`Character::spec`].

use crate::card::CardId;
use crate::relic::RelicId;

mod haunter;
mod keeper;

pub trait CharacterSpec: Send + Sync {
    fn id(&self) -> Character;
    fn name(&self) -> &'static str;
    /// One line for the character select.
    fn tagline(&self) -> &'static str;
    /// Energy at the start of every turn, before relics.
    fn base_energy(&self) -> i32;
    fn starter_deck(&self) -> Vec<CardId>;
    fn starter_relic(&self) -> RelicId;
    /// The portrait: six lines of box-drawing and block characters.
    fn art(&self) -> [&'static str; 6];
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Character {
    #[default]
    Haunter,
    Keeper,
}

impl Character {
    pub const ALL: [Character; 2] = [Character::Haunter, Character::Keeper];

    /// The character itself.
    pub fn spec(self) -> &'static dyn CharacterSpec {
        match self {
            Character::Haunter => &haunter::Haunter,
            Character::Keeper => &keeper::Keeper,
        }
    }

    pub fn name(self) -> &'static str {
        self.spec().name()
    }

    pub fn tagline(self) -> &'static str {
        self.spec().tagline()
    }

    /// Energy at the start of every turn, before relics.
    pub fn base_energy(self) -> i32 {
        self.spec().base_energy()
    }

    pub fn starter_deck(self) -> Vec<CardId> {
        self.spec().starter_deck()
    }

    pub fn starter_relic(self) -> RelicId {
        self.spec().starter_relic()
    }

    pub fn art(self) -> [&'static str; 6] {
        self.spec().art()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relic::Rarity;

    #[test]
    fn characters_have_their_own_energy() {
        assert_eq!(Character::Haunter.base_energy(), 3);
        assert_eq!(Character::Keeper.base_energy(), 2);
    }

    #[test]
    fn every_character_starts_with_its_own_twelve_cards_and_relic() {
        for ch in Character::ALL {
            assert_eq!(ch.spec().id(), ch);
            let deck = ch.starter_deck();
            assert_eq!(deck.len(), 12, "{ch:?}");
            assert!(deck.iter().all(|c| c.character() == Some(ch)), "{ch:?}");
            let relic = ch.starter_relic();
            assert_eq!(relic.rarity(), Rarity::Starter, "{ch:?}");
            assert_eq!(relic.character(), Some(ch), "{ch:?}");
            assert!(ch.art().iter().any(|l| !l.trim().is_empty()), "{ch:?}");
            assert!(!ch.name().is_empty() && !ch.tagline().is_empty());
        }
    }
}
