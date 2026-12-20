use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

/// Extra cards on the first turn of a combat.
const EXTRA_CARDS: i32 = 2;

pub struct PaleWick;

impl Relic for PaleWick {
    fn id(&self) -> RelicId {
        RelicId::PaleWick
    }
    fn name(&self) -> &'static str {
        "Pale Wick"
    }
    fn description(&self) -> &'static str {
        "On the first turn of each combat, draw 2 extra cards."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Starter
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn icon(&self) -> char {
        '\u{f0eb}' // lightbulb-o
    }

    fn awakened(&self) -> Option<RelicId> {
        Some(RelicId::WaxenWick)
    }

    fn bonus_draw(&self, c: &mut Combat) -> i32 {
        if c.turn != 1 {
            return 0;
        }
        c.relic_triggered(self.id());
        EXTRA_CARDS
    }
}
