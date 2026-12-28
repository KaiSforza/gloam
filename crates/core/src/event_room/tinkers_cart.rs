use super::{EventId, EventOption, EventSpec, Gain as G, PickKind, opt, walk_on};
use crate::ancient::Cost;

/// A cart of odds and ends: a choice of gray cards for coin, or a swap for one of yours.
pub struct TinkersCart;

impl EventSpec for TinkersCart {
    fn id(&self) -> EventId {
        EventId::TinkersCart
    }
    fn name(&self) -> &'static str {
        "The Tinker's Cart"
    }
    fn story(&self) -> &'static str {
        "A cart sits axle-deep in the mud, hung with pots, hooks and bundled cards no \
         deck has ever claimed. The tinker mends a hinge and talks to it. \"Coin, or a \
         fair swap. I'm not fussy which.\""
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Buy a find",
                Some(Cost::Gold(60)),
                None,
                vec![G::GrayChoice],
            ),
            opt(
                "Swap a card",
                None,
                None,
                vec![
                    G::Pick(PickKind::Remove),
                    G::GrayRandom {
                        count: 1,
                        rare_only: false,
                    },
                ],
            ),
            walk_on(),
        ]
    }
}
