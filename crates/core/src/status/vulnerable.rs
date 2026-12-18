use super::{Status, StatusSpec, Tone};

pub struct Vulnerable;

impl StatusSpec for Vulnerable {
    fn status(&self) -> Status {
        Status::Vulnerable
    }
    fn name(&self) -> &'static str {
        "Vulnerable"
    }
    fn explain(&self) -> &'static str {
        "Takes 50% more attack damage. Lasts that many turns, \
                 counting down by 1 at the end of its owner's turn."
    }
    fn glyph(&self) -> char {
        '\u{f05b}'
    }
    fn tone(&self) -> Tone {
        Tone::Bad
    }
    fn is_debuff(&self) -> bool {
        true
    }
    fn decays(&self) -> bool {
        true
    }
}
