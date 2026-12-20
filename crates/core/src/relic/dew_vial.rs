use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;

pub struct DewVial;

impl Relic for DewVial {
    fn id(&self) -> RelicId {
        RelicId::DewVial
    }
    fn name(&self) -> &'static str {
        "Dew Vial"
    }
    fn description(&self) -> &'static str {
        "Whenever Mush appears, gain 3 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰜀'
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::MushPlanted {
            s.block(3);
        }
    }
}
