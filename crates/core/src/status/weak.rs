use super::{Status, StatusSpec, Tone};

pub struct Weak;

impl StatusSpec for Weak {
    fn status(&self) -> Status {
        Status::Weak
    }
    fn name(&self) -> &'static str {
        "Weak"
    }
    fn explain(&self) -> &'static str {
        "Deals 25% less attack damage. Lasts that many turns, \
                 counting down by 1 at the end of its owner's turn."
    }
    fn glyph(&self) -> char {
        Status::Strength.glyph()
    }
    fn tone(&self) -> Tone {
        Tone::Dim
    }
    fn broken(&self) -> bool {
        true
    }
    fn is_debuff(&self) -> bool {
        true
    }
    fn decays(&self) -> bool {
        true
    }
}
