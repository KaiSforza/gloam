use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;

pub struct QuietBell;

impl Relic for QuietBell {
    fn id(&self) -> RelicId {
        RelicId::QuietBell
    }
    fn name(&self) -> &'static str {
        "Quiet Bell"
    }
    fn description(&self) -> &'static str {
        "When your discard pile is reshuffled, gain 4 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0f3}' // bell
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::Shuffle {
            s.block(4);
        }
    }
}
