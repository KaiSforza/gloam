use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct GraveWax;

impl Relic for GraveWax {
    fn id(&self) -> RelicId {
        RelicId::GraveWax
    }
    fn name(&self) -> &'static str {
        "Grave Wax"
    }
    fn description(&self) -> &'static str {
        "On the first turn of each combat, gain 14 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0c5}' // copy
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Bracing, 14);
        }
    }
}
