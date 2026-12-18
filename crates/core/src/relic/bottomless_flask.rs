use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct BottomlessFlask;

impl Relic for BottomlessFlask {
    fn id(&self) -> RelicId {
        RelicId::BottomlessFlask
    }
    fn name(&self) -> &'static str {
        "Bottomless Flask"
    }
    fn description(&self) -> &'static str {
        "X is 1 higher."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f0fc}' // beer
    }

    fn x_bonus(&self) -> i32 {
        1
    }
}
