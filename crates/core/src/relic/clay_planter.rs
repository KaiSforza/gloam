use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct ClayPlanter;

impl Relic for ClayPlanter {
    fn id(&self) -> RelicId {
        RelicId::ClayPlanter
    }
    fn name(&self) -> &'static str {
        "Clay Planter"
    }
    fn description(&self) -> &'static str {
        "If Mush is gone, Grow Mush 8 instead."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰓜'
    }

    fn mush_replant_hp(&self, _hp: i32) -> i32 {
        8
    }
}
