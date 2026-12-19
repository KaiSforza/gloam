use super::{Status, StatusSpec, Tone};
use crate::card::CardDef;

/// The first card of the turn is cheaper. Used up when a card is played, and
/// given again at the start of the next turn.
pub struct FirstLight;

impl StatusSpec for FirstLight {
    fn status(&self) -> Status {
        Status::FirstLight
    }
    fn name(&self) -> &'static str {
        "First Light"
    }
    fn explain(&self) -> &'static str {
        "The first card you play this turn costs less."
    }
    fn describe(&self, n: i32) -> String {
        format!("The first card you play this turn costs {n} less.")
    }
    fn glyph(&self) -> char {
        '\u{f06d}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
    fn cost_modifier(&self, stacks: i32, card: &CardDef) -> i32 {
        if card.unplayable { 0 } else { -stacks }
    }
}
