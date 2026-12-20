use super::{Incense, IncenseId, Reach, SEEDLING_GROWTH};
use crate::character::Character;
use crate::combat::Combat;

pub struct Seedling;

impl Incense for Seedling {
    fn id(&self) -> IncenseId {
        IncenseId::Seedling
    }
    fn name(&self) -> &'static str {
        "Seedling Incense"
    }
    fn description(&self) -> &'static str {
        "Throw: Grow Mush 8. He has to be out."
    }
    fn icon(&self) -> char {
        '\u{f18c}' // nf-fa-pagelines
    }
    fn reach(&self) -> Reach {
        Reach::Ally
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn weight(&self) -> u32 {
        2
    }
    fn price(&self) -> i32 {
        45
    }

    fn take_effect(&self, c: &mut Combat, _enemy: Option<usize>) {
        c.grow_mush(SEEDLING_GROWTH);
    }
}
