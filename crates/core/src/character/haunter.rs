use super::{Character, CharacterSpec};
use crate::card::{CardId, haunter_starter_deck};
use crate::relic::RelicId;

/// A hooded wraith with a long deer's skull and two horns: poison, many small hits, and
/// discards.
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
    /// Seen from the side, facing right (towards the enemies): two horns, a long
    /// deer's skull with its muzzle out in front, and a tattered cloak with a hand
    /// reaching out.
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╲╲   ╲╲           ",
            "   ╲╲   ╲╲          ",
            "    ╲╲   ╲╲         ",
            "   ▐█▄▄▄▄█▌▄▄▄▄▄▄   ",
            "  ▐██ ◉░░███████▄▄▄ ",
            "   ▀█▄▄▄▄▄▄▄▄▄▄▀▀▀▀▀",
            "   ▐██▌             ",
            " ▄██▀▀▀▀██▄═══╼     ",
            " ╲╱╲╱╲╱╲╱╲╱╲╱       ",
        ]
    }
    /// N horns, S skull, V the dark of the eye socket, E the eye, C cloak, A the
    /// reaching hand, T tatters.
    fn art_parts(&self) -> &'static [&'static str] {
        &[
            "  NN   NN           ",
            "   NN   NN          ",
            "    NN   NN         ",
            "   SSSSSSSSSSSSSS   ",
            "  SSS EVVSSSSSSSSSS ",
            "   SSSSSSSSSSSSSSSSS",
            "   CCCC             ",
            " CCCCCCCCCCAAAA     ",
            " TTTTTTTTTTTT       ",
        ]
    }
}
