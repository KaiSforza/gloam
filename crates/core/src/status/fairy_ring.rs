use super::{Status, StatusSpec, Tone};

pub struct FairyRing;

impl StatusSpec for FairyRing {
    fn status(&self) -> Status {
        Status::FairyRing
    }
    fn name(&self) -> &'static str {
        "Fairy Ring"
    }
    fn explain(&self) -> &'static str {
        "At the end of your turn, apply Spore to all enemies if Mush is alive."
    }
    fn glyph(&self) -> char {
        '󰽎'
    }
    fn tone(&self) -> Tone {
        Tone::Power
    }
    fn describe(&self, n: i32) -> String {
        format!("Your turn end: with Mush, apply {n} Spore to all.")
    }
    fn is_power(&self) -> bool {
        true
    }
}
