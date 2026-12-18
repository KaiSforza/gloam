use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct RustedSpur;

impl Relic for RustedSpur {
    fn id(&self) -> RelicId {
        RelicId::RustedSpur
    }
    fn name(&self) -> &'static str {
        "Rusted Spur"
    }
    fn description(&self) -> &'static str {
        "At the start of each combat, gain 1 Strength."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0ad}' // wrench
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Strength, 1);
    }
}
