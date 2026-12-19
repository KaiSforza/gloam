use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct CapHook;

impl Relic for CapHook {
    fn id(&self) -> RelicId {
        RelicId::CapHook
    }
    fn name(&self) -> &'static str {
        "Cap Hook"
    }
    fn description(&self) -> &'static str {
        "When an enemy kills Mush, gain 4 Block after the hit."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn icon(&self) -> char {
        '󰌸'
    }

    fn on_mush_killed(&self, c: &mut Combat) {
        c.gain_block(crate::event::Combatant::Player, 4);
        c.relic_triggered(self.id());
    }
}
