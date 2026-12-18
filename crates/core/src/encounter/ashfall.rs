use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct Ashfall;

impl EncounterSpec for Ashfall {
    fn id(&self) -> EncounterId {
        EncounterId::Ashfall
    }
    fn name(&self) -> &'static str {
        "Ashfall"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::SootSprite,
            EnemyKind::SootSprite,
            EnemyKind::SootSprite,
            EnemyKind::SootSprite,
        ]
    }
}
