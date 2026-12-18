use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct GhoulFeast;

impl EncounterSpec for GhoulFeast {
    fn id(&self) -> EncounterId {
        EncounterId::GhoulFeast
    }
    fn name(&self) -> &'static str {
        "Ghoul Feast"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::GravelGhoul,
            EnemyKind::HollowPenitent,
            EnemyKind::GravelGhoul,
        ]
    }
}
