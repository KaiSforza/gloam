use super::{Status, StatusSpec, Tone};

pub struct Miasma;

impl StatusSpec for Miasma {
    fn status(&self) -> Status {
        Status::Miasma
    }
    fn name(&self) -> &'static str {
        "Miasma"
    }
    fn explain(&self) -> &'static str {
        "At the start of your turn, applies Poison to ALL enemies."
    }
    fn describe(&self, n: i32) -> String {
        format!("Turn start: {n} Poison to ALL enemies.")
    }
    fn glyph(&self) -> char {
        '\u{f0c2}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
    fn is_power(&self) -> bool {
        true
    }
}
