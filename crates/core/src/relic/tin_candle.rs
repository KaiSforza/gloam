use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

pub struct TinCandle;

impl Relic for TinCandle {
    fn id(&self) -> RelicId {
        RelicId::TinCandle
    }
    fn name(&self) -> &'static str {
        "Tin Candle"
    }
    fn description(&self) -> &'static str {
        "On the first turn of each combat, gain 8 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0e9}' // umbrella
    }

    fn on_turn_start(&self, c: &mut Combat) {
        if c.turn == 1 {
            c.relic_triggered(self.id());
            c.gain_block(Combatant::Player, 8);
        }
    }
}
