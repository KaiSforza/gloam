//! Card faces: five lines each, one sprite file per card (`crates/art/data/cards`, named
//! after the card id in snake case, `bank_the_coals` for `BankTheCoals`). A card with no file
//! shows the placeholder.

use gloam_core::card::CardId;

/// The card's face: five lines of box-drawing and block characters.
pub fn card(id: CardId) -> [&'static str; 5] {
    let sprite = gloam_art::card_or_placeholder(&super::snake(&id));
    let art = sprite.idle().art;
    std::array::from_fn(|y| art.get(y).copied().unwrap_or(""))
}
