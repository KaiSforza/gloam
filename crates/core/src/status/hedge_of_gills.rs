use super::{Status, StatusSpec, Tone};

pub struct HedgeOfGills;

impl StatusSpec for HedgeOfGills {
    fn status(&self) -> Status {
        Status::HedgeOfGills
    }
    fn name(&self) -> &'static str {
        "Hedge of Gills"
    }
    fn explain(&self) -> &'static str {
        "When an enemy attack costs Mush HP, apply Spore to the attacker."
    }
    fn glyph(&self) -> char {
        '󰓦'
    }
    fn tone(&self) -> Tone {
        Tone::Power
    }
    fn describe(&self, n: i32) -> String {
        format!("Attack hurts Mush: give attacker {n} Spore.")
    }
    fn is_power(&self) -> bool {
        true
    }
}
