//! A throwaway status for engine tests; cfg(test) only, in no list.

use super::{Status, StatusSpec, Tone};
use crate::card::{CardDef, CardKind};

/// Attacks cost one less per stack.
pub struct ProbeHush;

impl StatusSpec for ProbeHush {
    fn status(&self) -> Status {
        Status::ProbeHush
    }
    fn name(&self) -> &'static str {
        "Probe Hush"
    }
    fn explain(&self) -> &'static str {
        "Attacks cost less."
    }
    fn glyph(&self) -> char {
        '\u{f0eb}'
    }
    fn tone(&self) -> Tone {
        Tone::Dim
    }

    fn cost_modifier(&self, stacks: i32, card: &CardDef) -> i32 {
        if card.kind == CardKind::Attack {
            -stacks
        } else {
            0
        }
    }
}
