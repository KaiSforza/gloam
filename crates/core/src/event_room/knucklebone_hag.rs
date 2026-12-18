use super::{EventId, EventOption, EventSpec, Gain as G, opt, walk_on};
use crate::ancient::Cost;

/// A gambler in the reeds: gold or blood on the throw of some bones.
pub struct KnuckleboneHag;

impl EventSpec for KnuckleboneHag {
    fn id(&self) -> EventId {
        EventId::KnuckleboneHag
    }
    fn name(&self) -> &'static str {
        "The Knucklebone Hag"
    }
    fn story(&self) -> &'static str {
        "A hunched woman sits on a stump in the reeds, rattling bones in a wooden \
                 bowl. \"One throw,\" she wheezes. \"Win, and the bog is generous. Lose, \
                 and it keeps what you put down.\""
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Wager gold",
                Some(Cost::Gold(40)),
                Some(50),
                vec![G::Gold(120)],
            ),
            opt(
                "Give blood",
                Some(Cost::HpPercent(15)),
                Some(100),
                vec![G::Relic],
            ),
            walk_on(),
        ]
    }
}
