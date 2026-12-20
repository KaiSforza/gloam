use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct Weatherglass;

impl Relic for Weatherglass {
    fn id(&self) -> RelicId {
        RelicId::Weatherglass
    }
    fn name(&self) -> &'static str {
        "Weatherglass"
    }
    fn description(&self) -> &'static str {
        "Enemies start each combat with 1 Weak."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f1da}' // history
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply(Status::Weak, 1);
        }
    }
}
