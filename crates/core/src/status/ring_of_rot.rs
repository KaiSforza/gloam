use super::{Status, StatusSpec, Tone};

pub struct RingOfRot;

impl StatusSpec for RingOfRot {
    fn status(&self) -> Status {
        Status::RingOfRot
    }
    fn name(&self) -> &'static str {
        "Ring of Rot"
    }
    fn explain(&self) -> &'static str {
        "When a card restores Mush's HP, apply Spore to all enemies."
    }
    fn glyph(&self) -> char {
        '󰴋'
    }
    fn tone(&self) -> Tone {
        Tone::Power
    }
    fn describe(&self, n: i32) -> String {
        format!("Card heals Mush: apply {n} Spore to all.")
    }
    fn is_power(&self) -> bool {
        true
    }
}
