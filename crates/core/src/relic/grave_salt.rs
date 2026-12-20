use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;

pub struct GraveSalt;

impl Relic for GraveSalt {
    fn id(&self) -> RelicId {
        RelicId::GraveSalt
    }
    fn name(&self) -> &'static str {
        "Grave Salt"
    }
    fn description(&self) -> &'static str {
        "Whenever an enemy dies, gain 4 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f10c}' // circle-o
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::EnemyDeath {
            s.block(4);
        }
    }
}
