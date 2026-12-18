use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct FuneralProcession;

impl EncounterSpec for FuneralProcession {
    fn id(&self) -> EncounterId {
        EncounterId::FuneralProcession
    }
    fn name(&self) -> &'static str {
        "Funeral Procession"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::WakeMourner,
            EnemyKind::CairnCrawler,
            EnemyKind::WakeMourner,
        ]
    }
}
