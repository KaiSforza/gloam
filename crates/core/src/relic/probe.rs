//! A throwaway relic for engine tests; cfg(test) only, in no list.

use super::{Rarity, Relic, RelicId};
use crate::card::{CardDef, CardKind};
use crate::character::Character;
use crate::combat::Combat;

/// Attacks cost 1 less.
pub struct ProbeLantern;

impl Relic for ProbeLantern {
    fn id(&self) -> RelicId {
        RelicId::ProbeLantern
    }
    fn name(&self) -> &'static str {
        "Probe Lantern"
    }
    fn description(&self) -> &'static str {
        "Attacks cost 1 less."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Boss
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0eb}'
    }

    fn cost_modifier(&self, _c: &Combat, card: &CardDef) -> i32 {
        if card.kind == CardKind::Attack { -1 } else { 0 }
    }
}
