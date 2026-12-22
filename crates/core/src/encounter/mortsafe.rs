use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct MortsafeEnc;

impl EncounterSpec for MortsafeEnc {
    fn id(&self) -> EncounterId {
        EncounterId::MortsafeEnc
    }
    fn name(&self) -> &'static str {
        "The Mortsafe"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::Mortsafe]
    }
}
