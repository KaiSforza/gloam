use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct ToadAndWisp;

impl EncounterSpec for ToadAndWisp {
    fn id(&self) -> EncounterId {
        EncounterId::ToadAndWisp
    }
    fn name(&self) -> &'static str {
        "Toad and Wisp"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::LanternToad, EnemyKind::BogWisp]
    }
}
