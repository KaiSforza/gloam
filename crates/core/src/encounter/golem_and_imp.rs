use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct GolemAndImp;

impl EncounterSpec for GolemAndImp {
    fn id(&self) -> EncounterId {
        EncounterId::GolemAndImp
    }
    fn name(&self) -> &'static str {
        "Golem and Imp"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::GlassGolem, EnemyKind::EmberImp]
    }
}
