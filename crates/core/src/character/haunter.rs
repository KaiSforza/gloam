use super::{Character, CharacterSpec};
use crate::card::{CardId, haunter_starter_deck};
use crate::relic::RelicId;

/// A hooded wraith: poison, many small hits, and discards.
pub struct Haunter;

impl CharacterSpec for Haunter {
    fn id(&self) -> Character {
        Character::Haunter
    }
    fn name(&self) -> &'static str {
        "The Haunter"
    }
    fn tagline(&self) -> &'static str {
        "A hooded wraith. Poison, many small hits and a hand to throw away."
    }
    fn base_energy(&self) -> i32 {
        3
    }
    fn starter_deck(&self) -> Vec<CardId> {
        haunter_starter_deck()
    }
    fn starter_relic(&self) -> RelicId {
        RelicId::PaleWick
    }
    /// Seen from the side, facing right (towards the enemies): the hood's mouth opens
    /// to the right, both eyes are near its front, and a hand reaches out.
    fn art(&self) -> [&'static str; 6] {
        [
            "     ▄▄▄▄▄▄▄▄     ",
            "   ▄██▀▀▀▀▀▀██▄   ",
            "  ██▀ ░░░░ ◉ ◉██▄ ",
            "  ██▄ ░░░░░▄▄▄█▀▀ ",
            "  ▀██▄▄▄▄▄██▀══╼  ",
            "   ╲╱╲╱╲╱╲╱╲╱╲╱   ",
        ]
    }
    /// H hood, V the dark inside it, E eyes, C body, A the reaching hand, T tatters.
    fn art_parts(&self) -> [&'static str; 6] {
        [
            "     HHHHHHHH     ",
            "   HHHHHHHHHHHH   ",
            "  HHH VVVV E EHHH ",
            "  HHH VVVVVHHHHHH ",
            "  CCCCCCCCCCCAAA  ",
            "   TTTTTTTTTTTT   ",
        ]
    }
}
