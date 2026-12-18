use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

pub struct GraveSalt;

impl Relic for GraveSalt {
    fn id(&self) -> RelicId {
        RelicId::GraveSalt
    }
    fn name(&self) -> &'static str {
        "Grave Salt"
    }
    fn description(&self) -> &'static str {
        "Whenever an enemy dies, gain 4 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f10c}' // circle-o
    }

    fn on_enemy_death(&self, c: &mut Combat, _dead: usize) {
        c.relic_triggered(self.id());
        c.gain_block(Combatant::Player, 4);
    }
}
