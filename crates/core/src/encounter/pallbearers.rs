use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct Pallbearers;

impl EncounterSpec for Pallbearers {
    fn id(&self) -> EncounterId {
        EncounterId::Pallbearers
    }
    fn name(&self) -> &'static str {
        "Pallbearers"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::Pallbearer, EnemyKind::Pallbearer]
    }
}
