//! Print every word that card text uses and the UI does not explain, with how many cards
//! use it and one example. Words that start with a capital are the likeliest game terms.
//! Usage: cargo run -q -p gloam --example card_words

use gloam_core::card::{CardId, CardRef};
use gloam_core::keyword::split_keywords;
use std::collections::BTreeMap;

fn main() {
    let mut words: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for id in CardId::ALL {
        for upgraded in [false, true] {
            let card = CardRef {
                id,
                upgraded,
                innate: false,
            };
            let text = card.def().description();
            for (keyword, piece) in split_keywords(&text) {
                if keyword.is_some() {
                    continue;
                }
                for w in piece.split(|c: char| !c.is_alphabetic()) {
                    if w.len() < 3 {
                        continue;
                    }
                    let e = words
                        .entry(w.to_string())
                        .or_insert((0, format!("{}: {text}", id.def().name)));
                    e.0 += 1;
                }
            }
        }
    }
    for (w, (n, example)) in &words {
        println!("{n:4} {w:<14} {example}");
    }
}
