use super::{EventId, EventOption, EventSpec, Gain as G, opt, walk_on};
use crate::ancient::Cost;

/// An auctioneer with a gavel of bone: gray cards for gold, or a rare one for blood.
/// Very rare.
pub struct Auction;

impl EventSpec for Auction {
    fn id(&self) -> EventId {
        EventId::Auction
    }
    fn name(&self) -> &'static str {
        "The Auction"
    }
    fn story(&self) -> &'static str {
        "Lanterns ring a sunken field. A hooded auctioneer raps a bone gavel on a \
         crate of unclaimed cards. \"Sold!\" they cry, to no one, and then look at you. \
         \"Ah. A bidder.\""
    }
    fn weight(&self) -> u32 {
        2
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Bid gold",
                Some(Cost::Gold(120)),
                None,
                vec![G::GrayRandom {
                    count: 2,
                    rare_only: false,
                }],
            ),
            opt(
                "Bid blood",
                Some(Cost::MaxHpPercent(20)),
                None,
                vec![G::GrayRandom {
                    count: 1,
                    rare_only: true,
                }],
            ),
            walk_on(),
        ]
    }
}
