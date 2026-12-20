use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

const POISON: i32 = 6;

pub struct ChaliceOfRot;

impl Relic for ChaliceOfRot {
    fn id(&self) -> RelicId {
        RelicId::ChaliceOfRot
    }
    fn name(&self) -> &'static str {
        "Chalice of Rot"
    }
    fn description(&self) -> &'static str {
        "Apply 6 Poison to ALL enemies at the start of combat. You can't heal at rest sites."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    /// The part of the description that is the price, shown in red.
    fn drawback_text(&self) -> Option<&'static str> {
        Some("You can't heal at rest sites.")
    }
    fn drawback(&self) -> Option<super::Drawback> {
        Some(super::Drawback::Ongoing)
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f000}' // glass
    }

    fn blocks_rest_heal(&self) -> bool {
        true
    }
    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply(Status::Poison, POISON);
        }
    }
}
