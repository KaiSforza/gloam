use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct GaleFlight;

impl EncounterSpec for GaleFlight {
    fn id(&self) -> EncounterId {
        EncounterId::GaleFlight
    }
    fn name(&self) -> &'static str {
        "Gale Flight"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::GaleHarrier,
            EnemyKind::GaleHarrier,
            EnemyKind::EmberImp,
        ]
    }
}
