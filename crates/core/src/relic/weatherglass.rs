use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct Weatherglass;

impl Relic for Weatherglass {
    fn id(&self) -> RelicId {
        RelicId::Weatherglass
    }
    fn name(&self) -> &'static str {
        "Weatherglass"
    }
    fn description(&self) -> &'static str {
        "Enemies start each combat with 1 Weak."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f1da}' // history
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        for i in 0..c.enemies.len() {
            c.apply_status(Combatant::Enemy(i), Status::Weak, 1);
        }
    }
}
