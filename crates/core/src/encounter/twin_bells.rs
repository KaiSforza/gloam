use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct TwinBells;

impl EncounterSpec for TwinBells {
    fn id(&self) -> EncounterId {
        EncounterId::TwinBells
    }
    fn name(&self) -> &'static str {
        "Twin Bells"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::TwinBell, EnemyKind::TwinBell]
    }
}
