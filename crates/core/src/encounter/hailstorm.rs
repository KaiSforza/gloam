use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct Hailstorm;

impl EncounterSpec for Hailstorm {
    fn id(&self) -> EncounterId {
        EncounterId::Hailstorm
    }
    fn name(&self) -> &'static str {
        "Hailstorm"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::HailWisp,
            EnemyKind::HailWisp,
            EnemyKind::CinderHound,
        ]
    }
}
