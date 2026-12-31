//! Choosing who walks the Mire.

/// The heading over the portraits.
pub fn heading(quick: bool) -> &'static str {
    if quick {
        "Quick Play: choose who walks the Mire"
    } else {
        "Choose who walks the Mire"
    }
}

/// The keys while the seed is being typed.
pub const SEED_KEYS: &str = "Type the seed   Backspace delete   Enter set   Esc cancel";

pub fn energy_per_turn(energy: impl std::fmt::Display) -> String {
    format!("{energy} a turn")
}

pub fn starting_deck(cards: usize) -> String {
    format!("Starting deck ({cards} cards)")
}
