use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;

pub struct CapHook;

impl Relic for CapHook {
    fn id(&self) -> RelicId {
        RelicId::CapHook
    }
    fn name(&self) -> &'static str {
        "Cap Hook"
    }
    fn description(&self) -> &'static str {
        "When an enemy kills Mush, gain 4 Block after the hit."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰌸'
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::MushKilled {
            s.block(4);
        }
    }
}
