use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct BurningWick;

impl Relic for BurningWick {
    fn id(&self) -> RelicId {
        RelicId::BurningWick
    }
    fn name(&self) -> &'static str {
        "Burning Wick"
    }
    fn description(&self) -> &'static str {
        "At the start of each combat, gain 2 Strength."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0f4}' // coffee
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Strength, 2);
    }
}
