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
mod witch;

pub trait CharacterSpec: Send + Sync {
    fn id(&self) -> Character;
    fn name(&self) -> &'static str;
    /// One line for the character select.
    fn tagline(&self) -> &'static str;
    /// Energy at the start of every turn, before relics.
    fn base_energy(&self) -> i32;
    fn starting_hp(&self) -> i32 {
        crate::run::STARTING_HP
    }
    fn starter_deck(&self) -> Vec<CardId>;
    fn starter_relic(&self) -> RelicId;
    /// The portrait in box-drawing and block characters.
    fn art(&self) -> &'static [&'static str];
    /// What each cell of the art is part of, one letter a cell (a space is nothing), so
    /// the screen can colour the parts. The letters are the character's own, and the
    /// screen has a colour for each. E is always an eye (the ◉).
    fn art_parts(&self) -> &'static [&'static str];
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Character {
    #[default]
    Haunter,
    Keeper,
    Witch,
}

impl Character {
    pub const ALL: [Character; 3] = [Character::Haunter, Character::Keeper, Character::Witch];

    /// The character itself.
    pub fn spec(self) -> &'static dyn CharacterSpec {
        match self {
            Character::Haunter => &haunter::Haunter,
            Character::Keeper => &keeper::Keeper,
            Character::Witch => &witch::Witch,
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

    pub fn art_parts(self) -> &'static [&'static str] {
        self.spec().art_parts()
    }

    pub fn art(self) -> &'static [&'static str] {
        self.spec().art()
    }
}

#[cfg(test)]
mod tests;
