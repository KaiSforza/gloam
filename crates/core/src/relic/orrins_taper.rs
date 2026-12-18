use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct OrrinsTaper;

impl Relic for OrrinsTaper {
    fn id(&self) -> RelicId {
        RelicId::OrrinsTaper
    }
    fn name(&self) -> &'static str {
        "Orrin's Taper"
    }
    fn description(&self) -> &'static str {
        "At the start of each combat, gain 1 Dexterity."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f06c}' // leaf
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Dexterity, 1);
    }
}
