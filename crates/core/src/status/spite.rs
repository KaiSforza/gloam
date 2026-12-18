use super::{Status, StatusSpec, Tone};

pub struct Spite;

impl StatusSpec for Spite {
    fn status(&self) -> Status {
        Status::Spite
    }
    fn name(&self) -> &'static str {
        "Spite"
    }
    fn explain(&self) -> &'static str {
        "Whenever you discard a card, deals damage to ALL enemies."
    }
    fn describe(&self, n: i32) -> String {
        format!("On discard: {n} damage to ALL enemies.")
    }
    fn glyph(&self) -> char {
        '\u{f0e7}'
    }
    fn tone(&self) -> Tone {
        Tone::Gold
    }
    fn is_power(&self) -> bool {
        true
    }
}
