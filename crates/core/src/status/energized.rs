use super::{Status, StatusSpec, Tone};

/// Energy that arrives at the start of your next turn: more when it is positive
/// (Energized), less when it is negative (Drained). One status, one sign.
pub struct Energized;

impl StatusSpec for Energized {
    fn status(&self) -> Status {
        Status::Energized
    }
    fn name(&self) -> &'static str {
        "Energized"
    }
    fn name_at(&self, n: i32) -> &'static str {
        if n < 0 { "Drained" } else { "Energized" }
    }
    fn explain(&self) -> &'static str {
        "Next turn you start with this much more Energy (Energized), or less (Drained). \
         It is used up then."
    }
    fn describe(&self, n: i32) -> String {
        if n < 0 {
            format!("Next turn you start with {} less Energy.", -n)
        } else {
            format!("Next turn you start with {n} more Energy.")
        }
    }
    fn glyph(&self) -> char {
        '\u{f1e6}' // plug
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
    fn signed(&self) -> bool {
        true
    }
}
