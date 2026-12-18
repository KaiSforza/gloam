use super::{EventId, EventOption, EventSpec, Gain as G, PickKind, opt, walk_on};
use crate::card::CardId;

/// Something small and hungry: Gnaw in the deck, for gold or an upgrade.
pub struct HungryReeds;

impl EventSpec for HungryReeds {
    fn id(&self) -> EventId {
        EventId::HungryReeds
    }
    fn name(&self) -> &'static str {
        "The Hungry Reeds"
    }
    fn story(&self) -> &'static str {
        "Pale reeds lean toward you without any wind. Something small and wet \
                 moves between the stalks. It is hungry, and it has picked you."
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Let it taste you",
                None,
                None,
                vec![G::Pick(PickKind::Upgrade), G::Card(CardId::Gnaw)],
            ),
            opt(
                "Let it feed",
                None,
                None,
                vec![G::Gold(200), G::Card(CardId::Gnaw)],
            ),
            walk_on(),
        ]
    }
}
