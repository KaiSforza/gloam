use super::{Status, StatusSpec, Tone};

pub struct Murk;

impl StatusSpec for Murk {
    fn status(&self) -> Status {
        Status::Murk
    }
    fn name(&self) -> &'static str {
        "Murk"
    }
    fn explain(&self) -> &'static str {
        "At the end of your turn, gain Block."
    }
    fn describe(&self, n: i32) -> String {
        format!("Turn end: gain {n} Block.")
    }
    fn glyph(&self) -> char {
        '\u{f186}'
    }
    fn tone(&self) -> Tone {
        Tone::Block
    }
    fn is_power(&self) -> bool {
        true
    }
}
