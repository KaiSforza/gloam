//! The deck, piles and combat-log viewers.

/// Heading of the deck viewer (the front end pads it).
pub fn deck_title(cards: usize) -> String {
    format!("Your deck ({cards})")
}

pub const PILES_TITLE: &str = "Draw, discard and exhaust piles";

/// Shown when the grid has no card to draw.
pub fn empty(filtered: bool) -> &'static str {
    if filtered {
        "no card matches these filters"
    } else {
        "empty"
    }
}

pub const UPGRADES_SHOWN: &str = "u: showing every card upgraded";

/// The keys of a viewer, under its grid.
pub fn keys(piles: bool) -> &'static str {
    if piles {
        "Tab or 1-3 switch piles   u shows upgrades"
    } else {
        "s sort   f type   r rarity   u shows every card upgraded"
    }
}

/// The keys of the combat log, and which lines are on screen.
pub fn log_status(first: usize, last: usize, total: usize) -> String {
    format!(
        "Up/Down, PgUp/PgDn or the wheel scroll   Home oldest   End newest   c or Esc close            lines {first}-{last} of {total}"
    )
}
