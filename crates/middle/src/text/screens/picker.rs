//! The card picker: upgrade, transform, remove and the opening-hand choice.

use crate::session::Pick;
use gloam_core::event_room::PickKind;

/// What to choose, for this kind of pick.
pub fn prompt(pick: Pick, kind: Option<PickKind>) -> &'static str {
    match (pick, kind) {
        (_, Some(PickKind::Upgrade)) => {
            "Choose a card to improve. You will see what it becomes first."
        }
        (Pick::ShopRemoval, _) => "Choose a card to pay to remove from your deck.",
        (Pick::Innate, _) => "Choose a card. It is in your opening hand every fight.",
        (_, Some(PickKind::Transform)) => "Choose a card to turn into a random one.",
        _ => "Choose a card to remove from your deck for good.",
    }
}

/// How to choose it, when nothing is marked for removal yet.
pub fn controls(pick: Pick, kind: Option<PickKind>) -> &'static str {
    if pick == Pick::Innate {
        "Arrows or the mouse move, Enter picks."
    } else if kind == Some(PickKind::Remove) {
        "Click or Enter marks a card, then Confirm removes it. Esc goes back."
    } else {
        "Arrows or the mouse move, Enter picks, Esc goes back."
    }
}

pub fn deck_count(cards: usize) -> String {
    format!("{cards} cards in your deck")
}
