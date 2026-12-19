use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

pub struct BloodLedger;

impl Relic for BloodLedger {
    fn id(&self) -> RelicId {
        RelicId::BloodLedger
    }
    fn name(&self) -> &'static str {
        "Blood Ledger"
    }
    fn description(&self) -> &'static str {
        "Whenever an enemy dies, gain 1 Energized."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f21e}' // heartbeat
    }

    fn on_enemy_death(&self, c: &mut Combat, _dead: usize) {
        c.relic_triggered(self.id());
        c.apply_status(Combatant::Player, Status::Energized, 1);
    }
}
