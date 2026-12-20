use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;

pub struct EmberLocket;

impl Relic for EmberLocket {
    fn id(&self) -> RelicId {
        RelicId::EmberLocket
    }
    fn name(&self) -> &'static str {
        "Ember Locket"
    }
    fn description(&self) -> &'static str {
        "Whenever you exhaust a card, gain 3 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0a3}' // certificate
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::Exhaust {
            s.block(3);
        }
    }
}
