use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;

pub struct OpeningSpark;

impl Relic for OpeningSpark {
    fn id(&self) -> RelicId {
        RelicId::OpeningSpark
    }
    fn name(&self) -> &'static str {
        "Opening Spark"
    }
    fn description(&self) -> &'static str {
        "Start each combat with 1 extra Energy on the first turn."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0d0}' // magic
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.next_turn_energy += 1;
    }
}
