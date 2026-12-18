use super::{EventId, EventOption, EventSpec, Gain as G, opt, walk_on};
use crate::card::CardId;

/// A collector who pays well and leaves a curse in the deck.
pub struct PaleTithe;

impl EventSpec for PaleTithe {
    fn id(&self) -> EventId {
        EventId::PaleTithe
    }
    fn name(&self) -> &'static str {
        "The Pale Tithe"
    }
    fn story(&self) -> &'static str {
        "A gaunt collector sits behind a table of small bones. \"The Mire gives,\" \
                 he says, not looking up. \"The Mire keeps a share. Pick which you carry.\""
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Take the relic",
                None,
                None,
                vec![G::Relic, G::Card(CardId::Doubt)],
            ),
            opt(
                "Take the coin",
                None,
                None,
                vec![G::Gold(150), G::Card(CardId::Ache)],
            ),
            walk_on(),
        ]
    }
}
