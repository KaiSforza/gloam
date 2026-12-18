use super::{EventId, EventOption, EventSpec, Gain as G, opt, walk_on};
use crate::card::CardId;

/// A warm bed: a big heal, and Torpor in the deck.
pub struct SleepersBed;

impl EventSpec for SleepersBed {
    fn id(&self) -> EventId {
        EventId::SleepersBed
    }
    fn name(&self) -> &'static str {
        "The Sleeper's Bed"
    }
    fn story(&self) -> &'static str {
        "A bed of dry moss in a hollow, warm and freshly made. The pillow still \
                 holds the shape of a head. Yours, perhaps. You are very tired."
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Sleep deep",
                None,
                None,
                vec![G::Heal(40), G::Card(CardId::Torpor)],
            ),
            opt("Close your eyes a moment", None, None, vec![G::Heal(15)]),
            walk_on(),
        ]
    }
}
