use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct CairnKingEnc;

impl EncounterSpec for CairnKingEnc {
    fn id(&self) -> EncounterId {
        EncounterId::CairnKingEnc
    }
    fn name(&self) -> &'static str {
        "The Cairn King"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Boss
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::CairnCrawler,
            EnemyKind::CairnKing,
            EnemyKind::CairnCrawler,
        ]
    }
}
