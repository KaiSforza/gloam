use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct Smokestack;

impl EncounterSpec for Smokestack {
    fn id(&self) -> EncounterId {
        EncounterId::Smokestack
    }
    fn name(&self) -> &'static str {
        "Smokestack"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::SmokeDrake, EnemyKind::CharredZealot]
    }
}
