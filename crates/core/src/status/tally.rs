use super::{Status, StatusSpec, Tone};

/// Each enemy that dies makes you stronger.
pub struct Tally;

impl StatusSpec for Tally {
    fn status(&self) -> Status {
        Status::Tally
    }
    fn name(&self) -> &'static str {
        "Tally"
    }
    fn explain(&self) -> &'static str {
        "Whenever an enemy dies, gain Strength. Minions don't count."
    }
    fn describe(&self, n: i32) -> String {
        format!("Enemy dies: gain {n} Strength. Minions don't count.")
    }
    fn glyph(&self) -> char {
        '\u{f0cb}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
}
