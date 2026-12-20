use super::{Incense, IncenseId, Reach, STONE_BLOCK};
use crate::combat::Combat;
use crate::event::Combatant;

pub struct Stone;

impl Incense for Stone {
    fn id(&self) -> IncenseId {
        IncenseId::Stone
    }
    fn name(&self) -> &'static str {
        "Stone Incense"
    }
    fn description(&self) -> &'static str {
        "Burn: gain 14 Block."
    }
    fn icon(&self) -> char {
        '\u{f219}' // nf-fa-diamond
    }
    fn reach(&self) -> Reach {
        Reach::Yourself
    }
    fn weight(&self) -> u32 {
        3
    }
    fn price(&self) -> i32 {
        40
    }

    fn take_effect(&self, c: &mut Combat, _enemy: Option<usize>) {
        c.gain_block(Combatant::Player, STONE_BLOCK);
    }
}
