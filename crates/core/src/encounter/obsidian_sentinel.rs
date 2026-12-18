use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct SentinelEnc;

impl EncounterSpec for SentinelEnc {
    fn id(&self) -> EncounterId {
        EncounterId::SentinelEnc
    }
    fn name(&self) -> &'static str {
        "Obsidian Sentinel"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Elite
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::ObsidianSentinel]
    }
}
