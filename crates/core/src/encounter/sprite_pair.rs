use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct SpritePair;

impl EncounterSpec for SpritePair {
    fn id(&self) -> EncounterId {
        EncounterId::SpritePair
    }
    fn name(&self) -> &'static str {
        "Sprite Pair"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::SootSprite, EnemyKind::SootSprite]
    }
}
