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

    pub fn art_parts(self) -> &'static [&'static str] {
        self.spec().art_parts()
    }

    pub fn art(self) -> &'static [&'static str] {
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

    #[test]
    fn the_art_is_labelled_cell_for_cell_tall_and_not_too_wide() {
        for ch in Character::ALL {
            let (art, parts) = (ch.art(), ch.art_parts());
            assert_eq!(art.len(), parts.len(), "{ch:?}");
            assert!(
                (8..=10).contains(&art.len()),
                "{ch:?} is {} tall",
                art.len()
            );
            let mut eyes = 0;
            for (y, (a, p)) in art.iter().zip(parts).enumerate() {
                assert_eq!(a.chars().count(), p.chars().count(), "{ch:?} row {y}");
                assert!(a.chars().count() <= 20, "{ch:?} row {y} is too wide");
                for (x, (c, l)) in a.chars().zip(p.chars()).enumerate() {
                    assert_eq!(c == ' ', l == ' ', "{ch:?} ({x},{y}): {c:?} vs {l:?}");
                    assert_eq!(c == '◉', l == 'E', "{ch:?} ({x},{y}): {c:?} vs {l:?}");
                    eyes += (c == '◉') as usize;
                }
            }
            assert!(eyes >= 1, "{ch:?} has no eyes");
        }
    }

    #[test]
    fn the_haunter_has_two_horns_and_a_long_skull() {
        let art = Character::Haunter.art();
        let parts = Character::Haunter.art_parts();
        // Two horns side by side in the top rows.
        let horns: Vec<usize> = parts[0].match_indices('N').map(|(i, _)| i).collect();
        assert_eq!(horns.len(), 4, "two horns, each two cells wide: {horns:?}");
        assert!(horns[2] - horns[1] > 1, "a gap between the horns");
        // A skull longer than it is tall, its muzzle reaching out past the eye.
        let skull = |row: &str| row.chars().filter(|c| *c == 'S').count();
        let rows: Vec<usize> = parts.iter().map(|p| skull(p)).collect();
        let longest = *rows.iter().max().unwrap();
        let tall = rows.iter().filter(|n| **n > 0).count();
        assert!(
            longest >= 3 * tall,
            "skull is {longest} long and {tall} tall"
        );
        let eye = art
            .iter()
            .find_map(|r| r.chars().position(|c| c == '◉'))
            .unwrap();
        let reach = parts.iter().filter_map(|p| p.rfind('S')).max().unwrap();
        assert!(reach >= eye + 8, "muzzle ends {reach}, eye is at {eye}");
    }
}
