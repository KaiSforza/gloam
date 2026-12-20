use super::{Character, CharacterSpec};
use crate::card::{CardId, haunter_starter_deck};
use crate::relic::RelicId;

/// An antlered wraith with a tattered cloak: poison, many small hits, and discards.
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
    /// Seen from the side, facing right (towards the enemies), with a short muzzle
    /// and a hand reaching out from the cloak.
    fn art(&self) -> &'static [&'static str] {
        &[
            " ╲╷    ╲╷           ",
            "  ╲┤    ╲ │         ",
            "   ╲╲     ╲╲        ",
            "    ▟██▜╲           ",
            "   ▐██╲─◉╲▄▄▄       ",
            "   ▐█▓▒░     ╲      ",
            "    ▀█▓▒╲────╯      ",
            "   ▄█▓▒░╲╲──╼       ",
            "   ▟██▓▒░ ╲╱        ",
            "  ▟███▓▒░░          ",
            "  ▐███▓▒▒░          ",
            " ▟████▓▒▒░░         ",
            " ▐████▓▓▒▒░         ",
            "▟█████▓▓▒▒░░        ",
            "▐█████▓▓▒▒░░        ",
            "░▒▓███▓▒▒░░░   ·    ",
            "░╱ ░╲╱ ░╲ ╱░        ",
            " ·  ╲╱     ·        ",
        ]
    }
    /// N antlers, F face, V shadow, E eye, C cloak, A reaching hand, T tatters.
    fn art_parts(&self) -> &'static [&'static str] {
        &[
            " NN    NN           ",
            "  NN    N N         ",
            "   NN     NN        ",
            "    CCCFF           ",
            "   CCCVVEFFFF       ",
            "   CCVVV     F      ",
            "    CCCCFFFFFF      ",
            "   CCCCCCAAAA       ",
            "   CCCCCC CC        ",
            "  CCCCCCCC          ",
            "  CCCCCCCC          ",
            " CCCCCCCCCC         ",
            " CCCCCCCCCC         ",
            "CCCCCCCCCCCC        ",
            "CCCCCCCCCCCC        ",
            "TTTTTTTTTTTT   T    ",
            "TT TTT TT TT        ",
            " T  TT     T        ",
        ]
    }
}
