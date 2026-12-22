use super::{Status, StatusSpec, Tone};

/// Marks a summoned enemy. It never changes: nothing adds to it or wears it down.
pub struct Minion;

impl StatusSpec for Minion {
    fn status(&self) -> Status {
        Status::Minion
    }
    fn name(&self) -> &'static str {
        "Minion"
    }
    fn explain(&self) -> &'static str {
        "Summoned. It runs away when the last enemy that isn't a minion dies. \
         Killing it gives nothing to kill-based relics."
    }
    fn counted(&self) -> bool {
        false
    }
    fn glyph(&self) -> char {
        '\u{f0c0}'
    }
    fn tone(&self) -> Tone {
        Tone::Power
    }
}
