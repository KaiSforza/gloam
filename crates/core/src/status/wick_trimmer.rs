use super::{Status, StatusSpec, Tone};
use crate::card::{CardDef, CardKind};

pub struct WickTrimmer;

impl StatusSpec for WickTrimmer {
    fn status(&self) -> Status {
        Status::WickTrimmer
    }
    fn name(&self) -> &'static str {
        "Wick Trimmer"
    }
    fn explain(&self) -> &'static str {
        "Your Attacks cost less."
    }
    fn describe(&self, n: i32) -> String {
        format!("Your Attacks cost {n} less.")
    }
    fn glyph(&self) -> char {
        '\u{f0c4}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
    fn is_power(&self) -> bool {
        true
    }
    fn cost_modifier(&self, stacks: i32, card: &CardDef) -> i32 {
        if card.kind == CardKind::Attack {
            -stacks
        } else {
            0
        }
    }
}
