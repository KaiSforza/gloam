use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct MimicDen;

impl EncounterSpec for MimicDen {
    fn id(&self) -> EncounterId {
        EncounterId::MimicDen
    }
    fn name(&self) -> &'static str {
        "Mimic Den"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::CoffinMimic, EnemyKind::BonePiper]
    }
}
