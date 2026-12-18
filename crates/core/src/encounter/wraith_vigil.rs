use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct WraithVigil;

impl EncounterSpec for WraithVigil {
    fn id(&self) -> EncounterId {
        EncounterId::WraithVigil
    }
    fn name(&self) -> &'static str {
        "Wraith Vigil"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::CandleWraith,
            EnemyKind::MarshCrawler,
            EnemyKind::CandleWraith,
        ]
    }
}
