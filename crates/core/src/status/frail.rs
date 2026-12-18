use super::{Status, StatusSpec, Tone};

pub struct Frail;

impl StatusSpec for Frail {
    fn status(&self) -> Status {
        Status::Frail
    }
    fn name(&self) -> &'static str {
        "Frail"
    }
    fn explain(&self) -> &'static str {
        "Gains 25% less Block. Lasts that many turns, \
                 counting down by 1 at the end of its owner's turn."
    }
    fn glyph(&self) -> char {
        '\u{f132}'
    }
    fn tone(&self) -> Tone {
        Tone::Dim
    }
    fn broken(&self) -> bool {
        true
    }
    fn is_debuff(&self) -> bool {
        true
    }
    fn decays(&self) -> bool {
        true
    }
}
