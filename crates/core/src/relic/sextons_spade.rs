use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct SextonsSpade;

impl Relic for SextonsSpade {
    fn id(&self) -> RelicId {
        RelicId::SextonsSpade
    }
    fn name(&self) -> &'static str {
        "Sexton's Spade"
    }
    fn description(&self) -> &'static str {
        "Enemies start each combat with 2 Vulnerable."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f1fd}' // birthday-cake
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply(Status::Vulnerable, 2);
        }
    }
}
