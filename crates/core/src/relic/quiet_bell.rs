use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;

pub struct QuietBell;

impl Relic for QuietBell {
    fn id(&self) -> RelicId {
        RelicId::QuietBell
    }
    fn name(&self) -> &'static str {
        "Quiet Bell"
    }
    fn description(&self) -> &'static str {
        "When your discard pile is reshuffled, gain 4 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0f3}' // bell
    }

    fn on_shuffle(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.gain_block(Combatant::Player, 4);
    }
}
