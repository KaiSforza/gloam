use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct MotherMire;

impl EncounterSpec for MotherMire {
    fn id(&self) -> EncounterId {
        EncounterId::MotherMire
    }
    fn name(&self) -> &'static str {
        "Mother Mire"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Boss
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        // The two Leeches are what she raises again when they fall.
        &[
            EnemyKind::MireLeech,
            EnemyKind::MotherMire,
            EnemyKind::MireLeech,
        ]
    }
}
