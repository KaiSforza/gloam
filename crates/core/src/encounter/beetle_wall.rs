use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct BeetleWall;

impl EncounterSpec for BeetleWall {
    fn id(&self) -> EncounterId {
        EncounterId::BeetleWall
    }
    fn name(&self) -> &'static str {
        "Beetle Wall"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::SlagBeetle,
            EnemyKind::StaticWisp,
            EnemyKind::SlagBeetle,
        ]
    }
}
