use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct CrawlerAndWraith;

impl EncounterSpec for CrawlerAndWraith {
    fn id(&self) -> EncounterId {
        EncounterId::CrawlerAndWraith
    }
    fn name(&self) -> &'static str {
        "Crawler and Wraith"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[EnemyKind::MarshCrawler, EnemyKind::CandleWraith]
    }
}
