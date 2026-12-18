use super::{Status, StatusSpec, Tone};

pub struct Thorns;

impl StatusSpec for Thorns {
    fn status(&self) -> Status {
        Status::Thorns
    }
    fn name(&self) -> &'static str {
        "Thorns"
    }
    fn explain(&self) -> &'static str {
        "Whenever you attack it, you take damage per hit."
    }
    fn describe(&self, n: i32) -> String {
        format!("Whenever you attack it, you take {n} damage per hit.")
    }
    fn glyph(&self) -> char {
        '\u{f069}'
    }
    fn tone(&self) -> Tone {
        Tone::Attack
    }
}
