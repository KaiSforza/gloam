//! Print every card with its rarity, for scripts that count a deck by rarity.
//! Usage: cargo run -q -p gloam --example card_rarities

use gloam_core::card::CardId;

fn main() {
    for c in CardId::ALL {
        println!("{}\t{}", c.def().name, c.rarity().name());
    }
}
