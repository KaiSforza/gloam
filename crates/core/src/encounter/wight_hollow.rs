use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct WightHollow;

impl EncounterSpec for WightHollow {
    fn id(&self) -> EncounterId {
        EncounterId::WightHollow
    }
    fn name(&self) -> &'static str {
        "Wight Hollow"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::TombWight,
            EnemyKind::TombWight,
            EnemyKind::BarrowCrow,
        ]
    }
}
