use super::{Status, StatusSpec, Tone};

pub struct Strength;

impl StatusSpec for Strength {
    fn status(&self) -> Status {
        Status::Strength
    }
    fn name(&self) -> &'static str {
        "Strength"
    }
    fn explain(&self) -> &'static str {
        "Adds to each attack's damage. Lasts the whole fight."
    }
    fn glyph(&self) -> char {
        '󰿖' // nf-md-arm_flex_outline
    }
    fn tone(&self) -> Tone {
        Tone::Attack
    }
}
