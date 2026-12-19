//! Print every card, base and upgraded, for balance audits.
//! Usage: cargo run -q -p gloam --example cards

use gloam_core::card::CardId;

fn main() {
    for id in CardId::ALL {
        let b = id.def();
        let u = id.upgraded_def();
        let owner = id
            .character()
            .map(|c| format!("{c:?}"))
            .unwrap_or_else(|| "Any".into());
        println!(
            "{} | {owner} | {:?} | {:?}\n  base [{}] {}\n  up   [{}] {}",
            b.name,
            id.rarity(),
            b.kind,
            b.cost,
            b.description().replace('\n', " "),
            u.cost,
            u.description().replace('\n', " "),
        );
    }
}
