use super::{Status, StatusSpec, Tone};

pub struct Poison;

impl StatusSpec for Poison {
    fn status(&self) -> Status {
        Status::Poison
    }
    fn name(&self) -> &'static str {
        "Poison"
    }
    fn explain(&self) -> &'static str {
        "At the start of its turn, loses that much HP (Block \
                 does not help), then Poison drops by 1."
    }
    fn glyph(&self) -> char {
        '\u{f043}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
    fn is_debuff(&self) -> bool {
        true
    }
}
