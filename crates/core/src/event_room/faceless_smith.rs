use super::{EventId, EventOption, EventSpec, Gain as G, opt, walk_on};
use crate::ancient::Cost;
use crate::card::CardId;

/// A smith with no face: two relics and a Brand that never leaves. Very rare.
pub struct FacelessSmith;

impl EventSpec for FacelessSmith {
    fn id(&self) -> EventId {
        EventId::FacelessSmith
    }
    fn name(&self) -> &'static str {
        "The Faceless Smith"
    }
    fn story(&self) -> &'static str {
        "A smith with a smooth, blank face works a forge that gives no heat. \
                 \"A mark is a thing you cannot put down,\" it says, in your own voice. \
                 \"I pay well for that.\""
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Take the brand",
                None,
                None,
                vec![G::Relic, G::Relic, G::Card(CardId::Brand)],
            ),
            opt(
                "Pay in blood instead",
                Some(Cost::MaxHpPercent(10)),
                None,
                vec![G::Relic],
            ),
            walk_on(),
        ]
    }
    fn weight(&self) -> u32 {
        2
    }
}
