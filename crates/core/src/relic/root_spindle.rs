use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct RootSpindle;

impl Relic for RootSpindle {
    fn id(&self) -> RelicId {
        RelicId::RootSpindle
    }
    fn name(&self) -> &'static str {
        "Root Spindle"
    }
    fn description(&self) -> &'static str {
        "Excess healing from cards gives Mush that much Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰉉'
    }

    fn on_mush_overheal(&self, c: &mut Combat, excess: i32) {
        c.give_mush_block(excess);
        c.relic_triggered(self.id());
    }
}
