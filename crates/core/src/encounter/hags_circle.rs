use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct HagsCircle;

impl EncounterSpec for HagsCircle {
    fn id(&self) -> EncounterId {
        EncounterId::HagsCircle
    }
    fn name(&self) -> &'static str {
        "Hag's Circle"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::SootHag,
            EnemyKind::CharredZealot,
            EnemyKind::SootHag,
        ]
    }
}
