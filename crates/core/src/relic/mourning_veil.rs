use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct MourningVeil;

impl Relic for MourningVeil {
    fn id(&self) -> RelicId {
        RelicId::MourningVeil
    }
    fn name(&self) -> &'static str {
        "Mourning Veil"
    }
    fn description(&self) -> &'static str {
        "At the end of each of your turns, gain 2 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f186}' // moon-o
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Murk, 2);
        }
    }
}
