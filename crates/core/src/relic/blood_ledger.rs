use super::{Rarity, Relic, RelicId, Trigger};
use crate::character::Character;
use crate::effect::Script;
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

    fn script(&self, when: Trigger, s: &mut Script) {
        if when == Trigger::EnemyDeath {
            s.apply_self(Status::Energized, 1);
        }
    }
}
