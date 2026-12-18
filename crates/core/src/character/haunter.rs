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
    fn art(&self) -> [&'static str; 6] {
        [
            "   ╭──────────╮",
            "  ╱ ▄▄▄▄▄▄▄▄▄▄ ╲",
            "  │ █◉      ◉█ │",
            "  │ █  ╲╱╲╱  █ │",
            "  │ ▀▄▄▄▄▄▄▄▄▀ │",
            "  ╰╲╱╲╱╲╱╲╱╲╱╲╱╯",
        ]
    }
}
