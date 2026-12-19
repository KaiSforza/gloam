//! A throwaway relic for engine tests; cfg(test) only, in no list.

use super::{Rarity, Relic, RelicId};
use crate::card::{Card, CardDef, CardKind};
use crate::character::Character;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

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
        Rarity::Ancient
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

/// X cards count 1 higher.
pub struct ProbeCandle;

impl Relic for ProbeCandle {
    fn id(&self) -> RelicId {
        RelicId::ProbeCandle
    }
    fn name(&self) -> &'static str {
        "Probe Candle"
    }
    fn description(&self) -> &'static str {
        "X is 1 higher."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0eb}'
    }

    fn x_bonus(&self) -> i32 {
        1
    }
}

/// Whenever a card is exhausted, gain 1 Energized.
pub struct ProbeAsh;

impl Relic for ProbeAsh {
    fn id(&self) -> RelicId {
        RelicId::ProbeAsh
    }
    fn name(&self) -> &'static str {
        "Probe Ash"
    }
    fn description(&self) -> &'static str {
        "Whenever a card is exhausted, gain 1 Energized."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0eb}'
    }

    fn on_exhaust(&self, c: &mut Combat, _card: &Card) {
        c.apply_status(Combatant::Player, Status::Energized, 1);
    }
}
