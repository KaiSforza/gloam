use super::{Status, StatusSpec, Tone};

pub struct Spore;

impl StatusSpec for Spore {
    fn status(&self) -> Status {
        Status::Spore
    }
    fn name(&self) -> &'static str {
        "Spore"
    }
    fn explain(&self) -> &'static str {
        "A Mush hit adds all Spore to its base damage, then halves Spore, rounded down. Spore does not tick or decay."
    }
    fn glyph(&self) -> char {
        '󰂵'
    }
    fn tone(&self) -> Tone {
        Tone::Bad
    }
    fn is_debuff(&self) -> bool {
        true
    }
}
