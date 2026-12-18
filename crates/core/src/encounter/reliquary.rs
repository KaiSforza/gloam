use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct ReliquaryEnc;

impl EncounterSpec for ReliquaryEnc {
    fn id(&self) -> EncounterId {
        EncounterId::ReliquaryEnc
    }
    fn name(&self) -> &'static str {
        "The Reliquary"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::Reliquary]
    }
}
