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
        "Adds all Spore to each hit of Mush's attacks and of the Witch's card attacks on this enemy. Then Mush's hit, or the card's attack, halves Spore, rounded down. Spore does not tick or decay."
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
