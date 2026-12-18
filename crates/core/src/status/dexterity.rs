use super::{Status, StatusSpec, Tone};

pub struct Dexterity;

impl StatusSpec for Dexterity {
    fn status(&self) -> Status {
        Status::Dexterity
    }
    fn name(&self) -> &'static str {
        "Dexterity"
    }
    fn explain(&self) -> &'static str {
        "Adds to each Block you gain. Lasts the whole fight."
    }
    fn glyph(&self) -> char {
        '\u{f132}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
}
