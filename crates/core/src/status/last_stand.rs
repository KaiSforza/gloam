use super::{Status, StatusSpec, Tone};

pub struct LastStand;

impl StatusSpec for LastStand {
    fn status(&self) -> Status {
        Status::LastStand
    }
    fn name(&self) -> &'static str {
        "Last Stand"
    }
    fn explain(&self) -> &'static str {
        "Once a fight, an enemy hit that would kill you leaves you at 1 HP."
    }
    fn glyph(&self) -> char {
        '\u{f0f3}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
    fn counted(&self) -> bool {
        false
    }
    fn is_power(&self) -> bool {
        true
    }
}
