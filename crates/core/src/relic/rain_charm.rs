use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct RainCharm;

impl Relic for RainCharm {
    fn id(&self) -> RelicId {
        RelicId::RainCharm
    }
    fn name(&self) -> &'static str {
        "Rain Charm"
    }
    fn description(&self) -> &'static str {
        "At the start of each of your turns, gain 3 Block."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0c9}' // bars
    }

    fn on_combat_start(&self, c: &mut Combat) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Dawnward, 3);
    }
}
