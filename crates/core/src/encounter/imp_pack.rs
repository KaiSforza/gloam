use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct ImpPack;

impl EncounterSpec for ImpPack {
    fn id(&self) -> EncounterId {
        EncounterId::ImpPack
    }
    fn name(&self) -> &'static str {
        "Imp Pack"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::EmberImp,
            EnemyKind::EmberImp,
            EnemyKind::StaticWisp,
        ]
    }
}
