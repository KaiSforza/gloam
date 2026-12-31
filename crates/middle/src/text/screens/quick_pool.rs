//! Quick Play's card pool.

use std::fmt::Display;

/// The banner: how many cards may be taken and how many are.
pub fn take_up_to(picks: impl Display, selected: usize) -> String {
    format!("Take up to {picks} ({selected} selected)")
}

pub const HOW_TO_PICK: &str =
    "Click a card to take it, and again to put it back. Arrows move, Enter toggles.";
