use super::{Status, StatusSpec, Tone};

pub struct EchoChamber;

impl StatusSpec for EchoChamber {
    fn status(&self) -> Status {
        Status::EchoChamber
    }
    fn name(&self) -> &'static str {
        "Echo Chamber"
    }
    fn explain(&self) -> &'static str {
        "The first card you play each turn is played twice."
    }
    fn glyph(&self) -> char {
        '\u{f0c5}'
    }
    fn tone(&self) -> Tone {
        Tone::Power
    }
    fn counted(&self) -> bool {
        false
    }
    fn is_power(&self) -> bool {
        true
    }
}
