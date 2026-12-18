use super::{Status, StatusSpec, Tone};

pub struct Fangs;

impl StatusSpec for Fangs {
    fn status(&self) -> Status {
        Status::Fangs
    }
    fn name(&self) -> &'static str {
        "Fangs"
    }
    fn explain(&self) -> &'static str {
        "Your attacks that get past Block apply Poison."
    }
    fn describe(&self, n: i32) -> String {
        format!("Unblocked hits apply {n} Poison.")
    }
    fn glyph(&self) -> char {
        '\u{f1b0}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
    fn is_power(&self) -> bool {
        true
    }
}
