use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

/// The most Block that carries into the next turn.
pub const KEPT_BLOCK: i32 = 12;

pub struct StillwaterPearl;

impl Relic for StillwaterPearl {
    fn id(&self) -> RelicId {
        RelicId::StillwaterPearl
    }
    fn name(&self) -> &'static str {
        "Stillwater Pearl"
    }
    fn description(&self) -> &'static str {
        "At the start of your turn, keep up to 12 Block instead of losing it all."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f192}' // dot-circle-o
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Steadfast, KEPT_BLOCK);
        }
    }
}
