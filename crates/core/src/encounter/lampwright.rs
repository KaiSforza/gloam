use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct LampwrightEnc;

impl EncounterSpec for LampwrightEnc {
    fn id(&self) -> EncounterId {
        EncounterId::LampwrightEnc
    }
    fn name(&self) -> &'static str {
        "The Lampwright"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Boss
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::BogWisp,
            EnemyKind::Lampwright,
            EnemyKind::BogWisp,
        ]
    }
}
