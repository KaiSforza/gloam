use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct SpritesAndImp;

impl EncounterSpec for SpritesAndImp {
    fn id(&self) -> EncounterId {
        EncounterId::SpritesAndImp
    }
    fn name(&self) -> &'static str {
        "Sprites and Imp"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::SootSprite,
            EnemyKind::EmberImp,
            EnemyKind::SootSprite,
        ]
    }
}
