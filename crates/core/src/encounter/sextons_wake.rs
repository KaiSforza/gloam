use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct SextonsWake;

impl EncounterSpec for SextonsWake {
    fn id(&self) -> EncounterId {
        EncounterId::SextonsWake
    }
    fn name(&self) -> &'static str {
        "The Sexton's Wake"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Boss
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::WakeMourner,
            EnemyKind::Sexton,
            EnemyKind::WakeMourner,
        ]
    }
}
