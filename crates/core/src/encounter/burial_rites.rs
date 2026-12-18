use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct BurialRites;

impl EncounterSpec for BurialRites {
    fn id(&self) -> EncounterId {
        EncounterId::BurialRites
    }
    fn name(&self) -> &'static str {
        "Burial Rites"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::BonePiper,
            EnemyKind::GravelGhoul,
            EnemyKind::WindingSheet,
        ]
    }
}
