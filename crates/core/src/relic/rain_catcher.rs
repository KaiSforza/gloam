use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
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

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Steadfast, KEPT_BLOCK);
    }
}
