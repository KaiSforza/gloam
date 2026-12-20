use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct RainCharm;

impl Relic for RainCharm {
    fn id(&self) -> RelicId {
        RelicId::RainCharm
    }
    fn name(&self) -> &'static str {
        "Rain Charm"
    }
    fn description(&self) -> &'static str {
        "At the start of each of your turns, gain 3 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0c9}' // bars
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Dawnward, 3);
        }
    }
}
