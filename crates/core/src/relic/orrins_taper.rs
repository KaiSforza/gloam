use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct OrrinsTaper;

impl Relic for OrrinsTaper {
    fn id(&self) -> RelicId {
        RelicId::OrrinsTaper
    }
    fn name(&self) -> &'static str {
        "Orrin's Taper"
    }
    fn description(&self) -> &'static str {
        "At the start of each combat, gain 1 Dexterity."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f06c}' // leaf
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Dexterity, 1);
        }
    }
}
