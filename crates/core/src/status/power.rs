use super::{Status, StatusSpec, Tone};

/// Charge for the next Attack: it is spent when an Attack is played.
pub struct Power;

impl StatusSpec for Power {
    fn status(&self) -> Status {
        Status::Power
    }
    fn name(&self) -> &'static str {
        "Power"
    }
    fn explain(&self) -> &'static str {
        "Your next Attack deals extra damage with every hit."
    }
    fn describe(&self, n: i32) -> String {
        format!("Your next Attack deals {n} extra damage with every hit.")
    }
    fn glyph(&self) -> char {
        '\u{f1e2}'
    }
    fn tone(&self) -> Tone {
        Tone::Attack
    }
}
