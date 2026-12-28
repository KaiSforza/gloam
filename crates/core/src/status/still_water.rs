use super::{Status, StatusSpec, Tone};

pub struct StillWater;

impl StatusSpec for StillWater {
    fn status(&self) -> Status {
        Status::StillWater
    }
    fn name(&self) -> &'static str {
        "Still Water"
    }
    fn explain(&self) -> &'static str {
        "You keep your hand at end of turn, and draw fewer cards each turn."
    }
    fn describe(&self, n: i32) -> String {
        format!("You keep your hand at end of turn. Draw {n} fewer each turn.")
    }
    fn glyph(&self) -> char {
        '\u{f0ac}'
    }
    fn tone(&self) -> Tone {
        Tone::Power
    }
    fn is_power(&self) -> bool {
        true
    }
}
