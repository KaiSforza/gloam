use super::{EventId, EventOption, EventSpec, Gain as G, opt, walk_on};
use crate::card::CardId;

/// A stranger keeps accounts of things owed: gray cards, and a curse written in the margin.
pub struct StrangersLedger;

impl EventSpec for StrangersLedger {
    fn id(&self) -> EventId {
        EventId::StrangersLedger
    }
    fn name(&self) -> &'static str {
        "The Stranger's Ledger"
    }
    fn story(&self) -> &'static str {
        "A stranger on a stump, turning the pages of a ledger as long as an arm. Your \
         name is already in it. \"Everything is owed to someone,\" they say. \"Choose \
         what you are owed, and how it is paid.\""
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Take your pick",
                None,
                None,
                vec![G::GrayChoice, G::Card(CardId::Doubt)],
            ),
            opt(
                "Take the lot",
                None,
                None,
                vec![
                    G::GrayRandom {
                        count: 2,
                        rare_only: false,
                    },
                    G::Card(CardId::Gnaw),
                ],
            ),
            walk_on(),
        ]
    }
}
