use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct CinderColossusEnc;

impl EncounterSpec for CinderColossusEnc {
    fn id(&self) -> EncounterId {
        EncounterId::CinderColossusEnc
    }
    fn name(&self) -> &'static str {
        "Cinder Colossus"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::CinderColossus]
    }
}
