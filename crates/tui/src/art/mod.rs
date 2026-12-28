//! Pictures. The rules crate knows nothing about how a card, enemy or character looks;
//! each table here is keyed by the id the rules crate hands out.

mod cards;

pub use cards::card;

#[cfg(test)]
mod tests;
