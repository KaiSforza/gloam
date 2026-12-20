use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

pub struct Fogbank;

impl Relic for Fogbank {
    fn id(&self) -> RelicId {
        RelicId::Fogbank
    }
    fn name(&self) -> &'static str {
        "Fogbank"
    }
    fn description(&self) -> &'static str {
        "At the start of each of your turns, apply 1 Poison to ALL enemies."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0d8}' // caret-up
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if matches!(when, Trigger::TurnStart(_)) {
            s.apply(Status::Poison, 1);
        }
    }
}
