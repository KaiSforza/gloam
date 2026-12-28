use super::{EventId, EventOption, EventSpec, Gain as G, opt, walk_on};
use crate::ancient::Cost;

/// A heap of what the Mire gave back: dig through it for luck, or bleed for a choice.
pub struct LostAndFound;

impl EventSpec for LostAndFound {
    fn id(&self) -> EventId {
        EventId::LostAndFound
    }
    fn name(&self) -> &'static str {
        "The Lost and Found"
    }
    fn story(&self) -> &'static str {
        "Boots, lanterns, a drowned saddle: the water has sorted everything it took \
         into one slick heap. Something at the bottom glints. The sharp edges are on \
         the outside."
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Rummage",
                None,
                Some(50),
                vec![G::GrayRandom {
                    count: 1,
                    rare_only: false,
                }],
            ),
            opt(
                "Dig deep",
                Some(Cost::HpPercent(10)),
                None,
                vec![G::GrayChoice],
            ),
            walk_on(),
        ]
    }
}
