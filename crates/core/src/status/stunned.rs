use super::{Status, StatusSpec, Tone};

pub struct Stunned;

impl StatusSpec for Stunned {
    fn status(&self) -> Status {
        Status::Stunned
    }
    fn name(&self) -> &'static str {
        "Stunned"
    }
    fn explain(&self) -> &'static str {
        "Skips its next turn."
    }
    fn glyph(&self) -> char {
        '\u{f04c}'
    }
    fn tone(&self) -> Tone {
        Tone::Gold
    }
    fn is_debuff(&self) -> bool {
        true
    }
}
