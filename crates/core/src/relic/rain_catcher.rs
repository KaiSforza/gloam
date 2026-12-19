use super::{Rarity, Relic, RelicId};
use crate::character::Character;

pub struct RainCatcher;

impl Relic for RainCatcher {
    fn id(&self) -> RelicId {
        RelicId::RainCatcher
    }
    fn name(&self) -> &'static str {
        "Rain Catcher"
    }
    fn description(&self) -> &'static str {
        "Mush keeps his Block at the start of your turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰖗'
    }

    fn keeps_mush_block(&self) -> bool {
        true
    }
}
