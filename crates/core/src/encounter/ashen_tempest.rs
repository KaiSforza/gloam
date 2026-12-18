use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct AshenTempestEnc;

impl EncounterSpec for AshenTempestEnc {
    fn id(&self) -> EncounterId {
        EncounterId::AshenTempestEnc
    }
    fn name(&self) -> &'static str {
        "The Ashen Tempest"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Boss
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::SootSprite,
            EnemyKind::AshenTempest,
            EnemyKind::SootSprite,
        ]
    }
}
