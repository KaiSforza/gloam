use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct LeechPair;

impl EncounterSpec for LeechPair {
    fn id(&self) -> EncounterId {
        EncounterId::LeechPair
    }
    fn name(&self) -> &'static str {
        "Leech Pair"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::MireLeech, EnemyKind::MireLeech]
    }
}
