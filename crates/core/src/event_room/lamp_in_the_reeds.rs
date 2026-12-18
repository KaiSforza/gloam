use super::{EventId, EventOption, EventSpec, Gain as G, opt, walk_on};
use crate::rewards::RoomKind;

/// A light in the reeds, and something holding it: an elite fight.
pub struct LampInTheReeds;

impl EventSpec for LampInTheReeds {
    fn id(&self) -> EventId {
        EventId::LampInTheReeds
    }
    fn name(&self) -> &'static str {
        "A Lamp in the Reeds"
    }
    fn story(&self) -> &'static str {
        "A lantern bobs above the black water, steady, patient. Whatever holds \
                 it up has not moved in a long time. It has noticed you."
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Follow the light",
                None,
                None,
                vec![G::Fight(RoomKind::Elite)],
            ),
            walk_on(),
        ]
    }
}
