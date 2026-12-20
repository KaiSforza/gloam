use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct AshfallHourglass;

impl Relic for AshfallHourglass {
    fn id(&self) -> RelicId {
        RelicId::AshfallHourglass
    }
    fn name(&self) -> &'static str {
        "Ashfall Hourglass"
    }
    fn description(&self) -> &'static str {
        "At the start of each combat, gain 2 Dexterity and 1 Strength."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '' // nf-fa-hourglass_half
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Dexterity, 2);
            s.apply_self(Status::Strength, 1);
        }
    }
}
