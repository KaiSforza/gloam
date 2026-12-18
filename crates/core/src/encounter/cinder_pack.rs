use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct CinderPack;

impl EncounterSpec for CinderPack {
    fn id(&self) -> EncounterId {
        EncounterId::CinderPack
    }
    fn name(&self) -> &'static str {
        "Cinder Pack"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::CinderHound,
            EnemyKind::CinderHound,
            EnemyKind::SootSprite,
        ]
    }
}
