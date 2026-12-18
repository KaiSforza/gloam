use super::{Status, StatusSpec, Tone};

pub struct Ritual;

impl StatusSpec for Ritual {
    fn status(&self) -> Status {
        Status::Ritual
    }
    fn name(&self) -> &'static str {
        "Ritual"
    }
    fn explain(&self) -> &'static str {
        "At the end of its turn, it gains Strength."
    }
    fn describe(&self, n: i32) -> String {
        format!("At the end of its turn, it gains {n} Strength.")
    }
    fn glyph(&self) -> char {
        '\u{f0d0}'
    }
    fn tone(&self) -> Tone {
        Tone::Power
    }
}
