use super::{Status, StatusSpec, Tone};

pub struct Ward;

impl StatusSpec for Ward {
    fn status(&self) -> Status {
        Status::Ward
    }
    fn name(&self) -> &'static str {
        "Ward"
    }
    fn explain(&self) -> &'static str {
        "Each hit from a card or Mush does only 1 damage and uses up one Ward."
    }
    fn describe(&self, n: i32) -> String {
        format!(
            "The next {n} hits from your cards or Mush do only 1 damage each. Poison is not a hit."
        )
    }
    fn glyph(&self) -> char {
        '\u{f09c}'
    }
    fn tone(&self) -> Tone {
        Tone::Block
    }
}
