use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct Graveside;

impl EncounterSpec for Graveside {
    fn id(&self) -> EncounterId {
        EncounterId::Graveside
    }
    fn name(&self) -> &'static str {
        "Graveside"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::GraveDigger, EnemyKind::WakeMourner]
    }
}
