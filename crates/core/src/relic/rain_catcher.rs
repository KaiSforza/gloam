use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
use crate::status::Status;

/// How much Block carries into the next turn.
const KEPT_BLOCK: i32 = 4;

pub struct RainCatcher;

impl Relic for RainCatcher {
    fn id(&self) -> RelicId {
        RelicId::RainCatcher
    }
    fn name(&self) -> &'static str {
        "Rain Catcher"
    }
    fn description(&self) -> &'static str {
        "At the start of your turn, keep up to 4 Block instead of losing it all."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰖗'
    }

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::CombatStart {
            s.apply_self(Status::Steadfast, KEPT_BLOCK);
        }
    }
}
