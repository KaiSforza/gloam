//! The act map and its side panel.

/// Heading of the map drawn over another screen.
pub fn overlay_title(act: u32) -> String {
    format!("The map, act {act}")
}

/// Before "You are at <room>".
pub const YOU_ARE_AT: &str = "You are at ";

/// When no room has been entered yet.
pub const NOT_SET_OUT: &str = "You have not set out yet.";

pub const DIMMED_ROOMS: &str = "Dimmed rooms are behind you.";

pub const CHOOSE_PATH: &str = "Choose your path";

/// The map's keys, after the arrows the front end draws. `quit`: the last key leaves the
/// game (not just the run).
pub fn keys(quit: bool) -> &'static str {
    if quit {
        "choose   Enter go   d deck   R relics   q quit"
    } else {
        "choose   Enter go   d deck   R relics   q menu"
    }
}

/// With Confirm choices on, a room tapped once waits for a second tap.
pub const TAP_AGAIN: &str = "Tap the room again to go in.";

/// The line under it that goes in (a click, or Enter).
pub const GO_IN: &str = "  [Enter] go in  ";

/// Under the map's keys: it is taller than the screen.
pub const SCROLL_HINT: &str = "PgUp/PgDn, the wheel or a swipe: scroll the map";

pub fn under_the_eye(ancient: &str) -> String {
    format!("Under the eye of {ancient}")
}

pub const PATH_CLOSED: &str = "The path is closed.";

pub const UNCLAIMED_REWARDS: &str = "Unclaimed rewards";

/// The rewards still to claim: "gold, a card, a relic".
pub fn unclaimed_list(gold: bool, card: bool, relic: bool) -> String {
    let mut what: Vec<&str> = Vec::new();
    if gold {
        what.push("gold");
    }
    if card {
        what.push("a card");
    }
    if relic {
        what.push("a relic");
    }
    what.join(", ")
}

pub const GO_BACK_FOR_REWARDS: &str =
    "  [r] go back for them (lost when you enter the next room)  ";

/// "You left the shop" / "You left the rest site".
pub fn left_room(shop: bool) -> String {
    let what = if shop { "the shop" } else { "the rest site" };
    format!("You left {what}")
}

pub const GO_BACK_IN: &str = "  [r] go back in  ";

pub fn deck_size(cards: usize) -> String {
    format!("Deck: {cards} cards")
}
