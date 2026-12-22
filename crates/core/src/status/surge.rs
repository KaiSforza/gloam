use super::{Status, StatusSpec, Tone};

/// Strength an enemy has only for its next move: the Slag Titan's Forge Armor.
pub struct Surge;

impl StatusSpec for Surge {
    fn status(&self) -> Status {
        Status::Surge
    }
    fn name(&self) -> &'static str {
        "Surge"
    }
    fn explain(&self) -> &'static str {
        "Extra Strength until its next move is over."
    }
    fn describe(&self, n: i32) -> String {
        format!("Surge: +{n} Strength until its next move is over.")
    }
    fn glyph(&self) -> char {
        '\u{f0a1}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
}
