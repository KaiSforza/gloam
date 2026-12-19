use super::{Status, StatusSpec, Tone};
use crate::card::CardDef;

/// Big cards cost less.
pub struct Soot;

impl StatusSpec for Soot {
    fn status(&self) -> Status {
        Status::Soot
    }
    fn name(&self) -> &'static str {
        "Soot Lens"
    }
    fn explain(&self) -> &'static str {
        "Cards that cost 3 or more cost less."
    }
    fn describe(&self, n: i32) -> String {
        format!("Cards that cost 3 or more cost {n} less.")
    }
    fn glyph(&self) -> char {
        '\u{f06e}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
    fn cost_modifier(&self, stacks: i32, card: &CardDef) -> i32 {
        if card.cost >= 3 && !card.unplayable && !card.x_cost {
            -stacks
        } else {
            0
        }
    }
}
