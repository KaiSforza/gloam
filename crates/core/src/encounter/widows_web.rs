use super::{EncounterId, EncounterSpec};
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;

pub struct WidowsWeb;

impl EncounterSpec for WidowsWeb {
    fn id(&self) -> EncounterId {
        EncounterId::WidowsWeb
    }
    fn name(&self) -> &'static str {
        "Widows' Web"
    }
    fn tier(&self) -> RoomKind {
        RoomKind::Normal
    }
    fn enemies(&self) -> &'static [EnemyKind] {
        &[
            EnemyKind::ShroudWidow,
            EnemyKind::ShroudWidow,
            EnemyKind::GraveDigger,
        ]
    }
}
