use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct ShadeAndWisp;

impl EncounterSpec for ShadeAndWisp {
    fn id(&self) -> EncounterId {
        EncounterId::ShadeAndWisp
    }
    fn name(&self) -> &'static str {
        "Shade and Wisp"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::ReedShade, EnemyKind::BogWisp]
    }
}
