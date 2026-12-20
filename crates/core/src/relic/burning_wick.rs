use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct BurningWick;

impl Relic for BurningWick {
    fn id(&self) -> RelicId {
        RelicId::BurningWick
    }
    fn name(&self) -> &'static str {
        "Burning Wick"
    }
    fn description(&self) -> &'static str {
        "At the start of each combat, gain 2 Strength."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0f4}' // coffee
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Strength, 2);
        }
    }
}
