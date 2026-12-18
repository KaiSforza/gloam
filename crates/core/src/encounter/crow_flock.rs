use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct CrowFlock;

impl EncounterSpec for CrowFlock {
    fn id(&self) -> EncounterId {
        EncounterId::CrowFlock
    }
    fn name(&self) -> &'static str {
        "Crow Flock"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::BarrowCrow,
            EnemyKind::BarrowCrow,
            EnemyKind::WindingSheet,
        ]
    }
}
