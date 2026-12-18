use super::{EventId, EventOption, EventSpec, Gain as G, PickKind, opt, walk_on};
use crate::ancient::Cost;

/// Drowned candles: improve or thin the deck, for a price.
pub struct WickShrine;

impl EventSpec for WickShrine {
    fn id(&self) -> EventId {
        EventId::WickShrine
    }
    fn name(&self) -> &'static str {
        "The Wick Shrine"
    }
    fn story(&self) -> &'static str {
        "A shrine of drowned candles, each wick a name. The wax is warm. It \
                 remembers every hand that has lit it, and asks something of the next."
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Light a wick",
                Some(Cost::HpPercent(8)),
                None,
                vec![G::Pick(PickKind::Upgrade)],
            ),
            opt(
                "Snuff a wick",
                Some(Cost::Gold(50)),
                None,
                vec![G::Pick(PickKind::Remove)],
            ),
            walk_on(),
        ]
    }
}
