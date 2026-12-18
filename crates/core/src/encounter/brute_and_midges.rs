use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct BruteAndMidges;

impl EncounterSpec for BruteAndMidges {
    fn id(&self) -> EncounterId {
        EncounterId::BruteAndMidges
    }
    fn name(&self) -> &'static str {
        "Brute and Midges"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::MireMidge,
            EnemyKind::TallowBrute,
            EnemyKind::MireMidge,
        ]
    }
}
