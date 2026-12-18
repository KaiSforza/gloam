use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct DrownedWarden;

impl EncounterSpec for DrownedWarden {
    fn id(&self) -> EncounterId {
        EncounterId::DrownedWarden
    }
    fn name(&self) -> &'static str {
        "The Drowned Warden"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::DrownedWarden]
    }
}
