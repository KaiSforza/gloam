use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct StormFront;

impl EncounterSpec for StormFront {
    fn id(&self) -> EncounterId {
        EncounterId::StormFront
    }
    fn name(&self) -> &'static str {
        "Storm Front"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::HailWisp,
            EnemyKind::CinderHound,
            EnemyKind::AshWretch,
        ]
    }
}
