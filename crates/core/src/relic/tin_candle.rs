use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct TinCandle;

impl Relic for TinCandle {
    fn id(&self) -> RelicId {
        RelicId::TinCandle
    }
    fn name(&self) -> &'static str {
        "Tin Candle"
    }
    fn description(&self) -> &'static str {
        "On the first turn of each combat, gain 8 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0e9}' // umbrella
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Bracing, 8);
        }
    }
}
