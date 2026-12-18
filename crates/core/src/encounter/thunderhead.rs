use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct ThunderheadEnc;

impl EncounterSpec for ThunderheadEnc {
    fn id(&self) -> EncounterId {
        EncounterId::ThunderheadEnc
    }
    fn name(&self) -> &'static str {
        "Thunderhead"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::Thunderhead]
    }
}
