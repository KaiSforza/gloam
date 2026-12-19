use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct MourningVeil;

impl Relic for MourningVeil {
    fn id(&self) -> RelicId {
        RelicId::MourningVeil
    }
    fn name(&self) -> &'static str {
        "Mourning Veil"
    }
    fn description(&self) -> &'static str {
        "At the end of each of your turns, gain 2 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f186}' // moon-o
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Murk, 2);
    }
}
