use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct SlagTitanEnc;

impl EncounterSpec for SlagTitanEnc {
    fn id(&self) -> EncounterId {
        EncounterId::SlagTitanEnc
    }
    fn name(&self) -> &'static str {
        "The Slag Titan"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Boss
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::CinderHound,
            EnemyKind::SlagTitan,
            EnemyKind::CinderHound,
        ]
    }
}
