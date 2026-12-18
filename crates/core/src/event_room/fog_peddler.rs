use super::{EventId, EventOption, EventSpec, Gain as G, PickKind, opt, walk_on};
use crate::card::CardId;

/// A peddler of grey vapor: Haze in the deck, for gold or an upgrade.
pub struct FogPeddler;

impl EventSpec for FogPeddler {
    fn id(&self) -> EventId {
        EventId::FogPeddler
    }
    fn name(&self) -> &'static str {
        "The Fog Peddler"
    }
    fn story(&self) -> &'static str {
        "A stooped figure sells jars of grey vapor from a cart with no wheels. \
                 \"Breathe it in,\" he whispers, \"and the mind goes quiet. Only for a \
                 while.\""
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Carry his jars",
                None,
                None,
                vec![G::Gold(100), G::Card(CardId::Haze), G::Card(CardId::Haze)],
            ),
            opt(
                "Breathe a jar",
                None,
                None,
                vec![G::Pick(PickKind::Upgrade), G::Card(CardId::Haze)],
            ),
            walk_on(),
        ]
    }
}
