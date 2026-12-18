use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct AshfallHourglass;

impl Relic for AshfallHourglass {
    fn id(&self) -> RelicId {
        RelicId::AshfallHourglass
    }
    fn name(&self) -> &'static str {
        "Ashfall Hourglass"
    }
    fn description(&self) -> &'static str {
        "At the start of each combat, gain 2 Dexterity and 1 Strength."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f13d}' // anchor
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Dexterity, 2);
        c.apply_status(Combatant::Player, Status::Strength, 1);
    }
}
