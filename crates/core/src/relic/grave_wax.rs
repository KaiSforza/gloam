use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

pub struct GraveWax;

impl Relic for GraveWax {
    fn id(&self) -> RelicId {
        RelicId::GraveWax
    }
    fn name(&self) -> &'static str {
        "Grave Wax"
    }
    fn description(&self) -> &'static str {
        "On the first turn of each combat, gain 14 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0c5}' // copy
    }

    fn on_turn_start(&self, c: &mut Combat) {
        if c.turn == 1 {
            c.relic_triggered(self.id());
            c.gain_block(Combatant::Player, 14);
        }
    }
}
