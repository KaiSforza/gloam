use super::{Status, StatusSpec, Tone};

/// Block at the start of your next turn, once.
pub struct Bracing;

impl StatusSpec for Bracing {
    fn status(&self) -> Status {
        Status::Bracing
    }
    fn name(&self) -> &'static str {
        "Bracing"
    }
    fn explain(&self) -> &'static str {
        "At the start of your next turn, gain Block. Used up then."
    }
    fn describe(&self, n: i32) -> String {
        format!("Next turn start: gain {n} Block.")
    }
    fn glyph(&self) -> char {
        '\u{f0e9}'
    }
    fn tone(&self) -> Tone {
        Tone::Block
    }
}
