use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct WickClippings;

impl Relic for WickClippings {
    fn id(&self) -> RelicId {
        RelicId::WickClippings
    }
    fn name(&self) -> &'static str {
        "Wick Clippings"
    }
    fn description(&self) -> &'static str {
        "When you exhaust a card, gain 1 Energized."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn icon(&self) -> char {
        '\u{f0c4}' // scissors
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::Exhaust {
            s.apply_self(Status::Energized, 1);
        }
    }
}
