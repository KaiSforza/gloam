use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct HoundAndWisp;

impl EncounterSpec for HoundAndWisp {
    fn id(&self) -> EncounterId {
        EncounterId::HoundAndWisp
    }
    fn name(&self) -> &'static str {
        "Hound and Wisp"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::RotHound, EnemyKind::BogWisp]
    }
}
