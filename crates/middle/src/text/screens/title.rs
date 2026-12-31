//! The title screen and its confirmation.

pub const TAGLINE: &str = "a deck-building roguelike";

pub const BLURB: &str = "They walk the Mire alone.";

/// What a new run would cost you.
pub fn saved_run_lost(seed: impl std::fmt::Display, act: impl std::fmt::Display) -> String {
    format!("Your saved run (seed {seed}, act {act}) will be lost.")
}

/// Heading of the confirmation (the front end pads it).
pub const CONFIRM_TITLE: &str = "Start a new run?";

pub const CONFIRM_NEW: &str = "Are you sure you want to start a new run?";

pub const CONTINUE_KEEPS: &str = "Continue run keeps it.";
