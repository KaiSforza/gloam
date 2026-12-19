use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct HoundAndLeeches;

impl EncounterSpec for HoundAndLeeches {
    fn id(&self) -> EncounterId {
        EncounterId::HoundAndLeeches
    }
    fn name(&self) -> &'static str {
        "Hound and Leeches"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::MireLeech,
            EnemyKind::RotHound,
            EnemyKind::MireLeech,
        ]
    }
}
