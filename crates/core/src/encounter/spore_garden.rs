use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct SporeGarden;

impl EncounterSpec for SporeGarden {
    fn id(&self) -> EncounterId {
        EncounterId::SporeGarden
    }
    fn name(&self) -> &'static str {
        "Spore Garden"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::SporeCluster,
            EnemyKind::CinderMoth,
            EnemyKind::SporeCluster,
        ]
    }
}
