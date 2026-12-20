use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

/// Extra cards on the first turn of a combat, and on each turn after it.
const FIRST_TURN: i32 = 3;
const LATER_TURNS: i32 = 1;

/// Pale Wick, awakened by a Crucible.
pub struct WaxenWick;

impl Relic for WaxenWick {
    fn id(&self) -> RelicId {
        RelicId::WaxenWick
    }
    fn name(&self) -> &'static str {
        "Waxen Wick"
    }
    fn description(&self) -> &'static str {
        "On the first turn of each combat, draw 3 extra cards. Each later turn, draw 1 extra card."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn icon(&self) -> char {
        '\u{f0ed}' // cloud-download
    }

    fn bonus_draw(&self, c: &mut Combat) -> i32 {
        c.relic_triggered(self.id());
        if c.turn == 1 { FIRST_TURN } else { LATER_TURNS }
    }
}
