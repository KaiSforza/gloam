use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct CairnGarden;

impl EncounterSpec for CairnGarden {
    fn id(&self) -> EncounterId {
        EncounterId::CairnGarden
    }
    fn name(&self) -> &'static str {
        "Cairn Garden"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::CairnCrawler, EnemyKind::ShroudWidow]
    }
}
