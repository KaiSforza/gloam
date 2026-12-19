use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct SheetAndPenitent;

impl EncounterSpec for SheetAndPenitent {
    fn id(&self) -> EncounterId {
        EncounterId::SheetAndPenitent
    }
    fn name(&self) -> &'static str {
        "Sheet and Penitent"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::WindingSheet, EnemyKind::HollowPenitent]
    }
}
