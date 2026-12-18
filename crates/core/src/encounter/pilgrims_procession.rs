use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct PilgrimsProcession;

impl EncounterSpec for PilgrimsProcession {
    fn id(&self) -> EncounterId {
        EncounterId::PilgrimsProcession
    }
    fn name(&self) -> &'static str {
        "Pilgrims' Procession"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::GutterRat,
            EnemyKind::HollowPilgrim,
            EnemyKind::GutterRat,
        ]
    }
}
