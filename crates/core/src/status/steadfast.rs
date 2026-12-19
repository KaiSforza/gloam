use super::{Status, StatusSpec, Tone};

/// Block that survives into your next turn, up to this much.
pub struct Steadfast;

impl StatusSpec for Steadfast {
    fn status(&self) -> Status {
        Status::Steadfast
    }
    fn name(&self) -> &'static str {
        "Steadfast"
    }
    fn explain(&self) -> &'static str {
        "At the start of your turn, keep some of your Block."
    }
    fn describe(&self, n: i32) -> String {
        format!("Turn start: keep up to {n} Block.")
    }
    fn glyph(&self) -> char {
        '\u{f023}'
    }
    fn tone(&self) -> Tone {
        Tone::Block
    }
}
