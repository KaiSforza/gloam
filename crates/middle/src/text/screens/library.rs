//! The library's key hints and the sentences of its panels.

use crate::session::{LibFocus, LibTab};

/// The keys of the library, along its bottom row.
pub fn keys(tab: LibTab, focus: LibFocus) -> &'static str {
    match tab {
        _ if focus == LibFocus::Filters => {
            "up/down move   space or Enter: in, out, off   c clear   f or right back to the list   Esc back"
        }
        LibTab::Cards => {
            "Tab or 1-9 switch   arrows move   wheel scrolls   f filters   c clear   u upgraded cards   Esc back"
        }
        LibTab::Relics | LibTab::Incense | LibTab::Effects => {
            "Tab or 1-9 switch   arrows move   wheel scrolls   f filters   c clear   Esc back"
        }
        LibTab::Enemies => {
            "Tab or 1-9 switch   arrows move   a next animation   f filters   c clear   Esc back"
        }
        LibTab::Encounters => {
            "Tab or 1-9 switch   arrows move   PgUp/PgDn scroll   f filters   c clear   Esc back"
        }
        LibTab::Guide => "Tab or 1-9 switch   up/down pick a page   PgUp/PgDn scroll   Esc back",
        LibTab::Ancients => {
            "Tab or 1-9 switch   arrows move   Enter shows the whole picture   Esc back"
        }
        LibTab::Characters => "Tab or 1-9 switch   arrows move   Esc back",
    }
}

/// Where the cursor is in the card grid: "3 of 40   rows 1-5 of 8   ".
pub fn card_position(
    at: usize,
    total: usize,
    first_row: usize,
    last_row: usize,
    rows: usize,
) -> String {
    format!("{at} of {total}   rows {first_row}-{last_row} of {rows}   ")
}

pub const UPGRADES_ON: &str = "u: showing upgraded cards";

pub const UPGRADES_OFF: &str = "u: show upgraded cards";

/// Under an ancient's picture.
pub const PICTURE_BACK: &str = "Esc, Enter or a click goes back";

/// The button under an ancient's detail panel.
pub const PICTURE_BUTTON: &str = "[ See the whole picture (Enter) ]";

/// "Offers boons at the start of " (then the act, in colour).
pub const BOONS_AT_START: &str = "Offers boons at the start of ";

pub const BOSS_AT_END: &str = "Boss at the end: ";

pub const GIFT_AND_BARGAINS: &str =
    "One gift and two bargains are offered. A gift is free; a bargain has a price.";
