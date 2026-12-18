use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct ToadAndHound;

impl EncounterSpec for ToadAndHound {
    fn id(&self) -> EncounterId {
        EncounterId::ToadAndHound
    }
    fn name(&self) -> &'static str {
        "Toad and Hound"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::LanternToad, EnemyKind::RotHound]
    }
}
