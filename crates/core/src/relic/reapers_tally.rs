use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct ReapersTally;

impl Relic for ReapersTally {
    fn id(&self) -> RelicId {
        RelicId::ReapersTally
    }
    fn name(&self) -> &'static str {
        "Reaper's Tally"
    }
    fn description(&self) -> &'static str {
        "Whenever an enemy dies, gain 1 Strength. Minions don't count."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0ca}' // list-ul
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Tally, 1);
        }
    }
}
