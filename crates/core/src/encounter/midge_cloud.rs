use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct MidgeCloud;

impl EncounterSpec for MidgeCloud {
    fn id(&self) -> EncounterId {
        EncounterId::MidgeCloud
    }
    fn name(&self) -> &'static str {
        "Midge Cloud"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::MireMidge,
            EnemyKind::MireMidge,
            EnemyKind::MireMidge,
            EnemyKind::MireMidge,
        ]
    }
}
