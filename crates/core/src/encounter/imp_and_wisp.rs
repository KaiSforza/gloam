use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct ImpAndWisp;

impl EncounterSpec for ImpAndWisp {
    fn id(&self) -> EncounterId {
        EncounterId::ImpAndWisp
    }
    fn name(&self) -> &'static str {
        "Imp and Wisp"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::EmberImp, EnemyKind::HailWisp]
    }
}
