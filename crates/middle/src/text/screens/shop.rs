//! The Peddler's shop and its removal service.

/// How short you are of a price.
pub fn short_by(gold: i32) -> String {
    format!("Short by {gold} gold.")
}

pub const REMOVAL_BLURB: &str = "Pay to remove a card from your deck.";

pub const REMOVAL_DONE: &str = "Done here: one removal per shop.";

/// How the removal price grows: `step` more each time, `next` for the next one.
pub fn removal_growth(step: i32, next: i32) -> String {
    format!("Each removal costs {step} more than the last. The next one is {next}.")
}

pub fn removed_so_far(removals: u32) -> String {
    format!("Removed so far this run: {removals}")
}
