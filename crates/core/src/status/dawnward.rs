use super::{Status, StatusSpec, Tone};

/// Block at the start of every turn of yours.
pub struct Dawnward;

impl StatusSpec for Dawnward {
    fn status(&self) -> Status {
        Status::Dawnward
    }
    fn name(&self) -> &'static str {
        "Dawnward"
    }
    fn explain(&self) -> &'static str {
        "At the start of your turn, gain Block."
    }
    fn describe(&self, n: i32) -> String {
        format!("Turn start: gain {n} Block.")
    }
    fn glyph(&self) -> char {
        '\u{f185}'
    }
    fn tone(&self) -> Tone {
        Tone::Block
    }
}
