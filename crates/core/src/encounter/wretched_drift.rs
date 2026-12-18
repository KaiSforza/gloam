use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct WretchedDrift;

impl EncounterSpec for WretchedDrift {
    fn id(&self) -> EncounterId {
        EncounterId::WretchedDrift
    }
    fn name(&self) -> &'static str {
        "Wretched Drift"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::AshWretch,
            EnemyKind::SootSprite,
            EnemyKind::AshWretch,
        ]
    }
}
