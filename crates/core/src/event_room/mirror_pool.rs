use super::{EventId, EventOption, EventSpec, Gain as G, PickKind, opt, walk_on};

/// Still water: transform a card, or drink and heal.
pub struct MirrorPool;

impl EventSpec for MirrorPool {
    fn id(&self) -> EventId {
        EventId::MirrorPool
    }
    fn name(&self) -> &'static str {
        "The Mirror Pool"
    }
    fn story(&self) -> &'static str {
        "Still black water, and in it a version of you that never took the \
                 Mire's road. It does not look unhappy. It looks like it is waiting."
    }
    fn options(&self) -> Vec<EventOption> {
        vec![
            opt(
                "Step through",
                None,
                None,
                vec![G::Pick(PickKind::Transform)],
            ),
            opt("Drink", None, None, vec![G::Heal(25)]),
            walk_on(),
        ]
    }
}
