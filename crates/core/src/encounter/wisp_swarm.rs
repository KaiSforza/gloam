use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct WispSwarm;

impl EncounterSpec for WispSwarm {
    fn id(&self) -> EncounterId {
        EncounterId::WispSwarm
    }
    fn name(&self) -> &'static str {
        "Wisp Swarm"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::BogWisp, EnemyKind::BogWisp, EnemyKind::BogWisp]
    }
}
