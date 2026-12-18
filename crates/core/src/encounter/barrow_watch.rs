use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct BarrowWatch;

impl EncounterSpec for BarrowWatch {
    fn id(&self) -> EncounterId {
        EncounterId::BarrowWatch
    }
    fn name(&self) -> &'static str {
        "Barrow Watch"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::GraveDigger,
            EnemyKind::CairnCrawler,
            EnemyKind::GraveDigger,
        ]
    }
}
