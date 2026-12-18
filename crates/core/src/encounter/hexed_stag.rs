use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct HexedStag;

impl EncounterSpec for HexedStag {
    fn id(&self) -> EncounterId {
        EncounterId::HexedStag
    }
    fn name(&self) -> &'static str {
        "The Hexed Stag"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::HexedStag]
    }
}
