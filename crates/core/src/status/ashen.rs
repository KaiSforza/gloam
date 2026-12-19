use super::{Status, StatusSpec, Tone};
use crate::card::CardDef;

/// Free cards are not free.
pub struct Ashen;

impl StatusSpec for Ashen {
    fn status(&self) -> Status {
        Status::Ashen
    }
    fn name(&self) -> &'static str {
        "Ashen"
    }
    fn explain(&self) -> &'static str {
        "Cards that cost 0 cost more."
    }
    fn describe(&self, n: i32) -> String {
        format!("Cards that cost 0 cost {n} more.")
    }
    fn glyph(&self) -> char {
        '\u{f071}'
    }
    fn tone(&self) -> Tone {
        Tone::Bad
    }
    fn is_debuff(&self) -> bool {
        true
    }
    fn cost_modifier(&self, stacks: i32, card: &CardDef) -> i32 {
        if card.cost == 0 && !card.unplayable && !card.x_cost {
            stacks
        } else {
            0
        }
    }
}
