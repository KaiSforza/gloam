use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct OssuaryKnightEnc;

impl EncounterSpec for OssuaryKnightEnc {
    fn id(&self) -> EncounterId {
        EncounterId::OssuaryKnightEnc
    }
    fn name(&self) -> &'static str {
        "Ossuary Knight"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::OssuaryKnight]
    }
}
