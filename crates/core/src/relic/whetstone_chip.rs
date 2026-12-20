use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

const EXTRA_DAMAGE: i32 = 4;

pub struct WhetstoneChip;

impl Relic for WhetstoneChip {
    fn id(&self) -> RelicId {
        RelicId::WhetstoneChip
    }
    fn name(&self) -> &'static str {
        "Whetstone Chip"
    }
    fn description(&self) -> &'static str {
        "Each hit of the first Attack you play each combat deals 4 extra damage."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0e7}' // bolt
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Power, EXTRA_DAMAGE);
        }
    }
}
