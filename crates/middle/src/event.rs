//! What a command did, for a front end to show: the game state is already changed, this
//! says what happened so a screen can animate or announce it.

use gloam_core::card::CardRef;

/// What was taken from the spoils.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimKind {
    /// A card, now in the deck.
    Card(CardRef),
    /// This much gold, whether taken as the gold reward or instead of a card.
    Gold(i32),
    Relic,
    Incense,
}

/// What was bought in the shop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuyKind {
    Card,
    Relic,
    Incense,
    Gray,
    /// An offer of Quick Play's free shop.
    Offer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEvent {
    /// A reward was claimed. `index` is the card's place in the choice for a card, else 0.
    Claimed { kind: ClaimKind, index: usize },
    /// The shop sold the item of `kind` at `index` of its row.
    Bought { kind: BuyKind, index: usize },
    /// The Quick Play pool's picks changed (a card toggled, or the picks confirmed).
    PoolChanged,
    /// A card of the deck was chosen and the pick done.
    Picked,
    /// The player walked out of the room (or the event).
    Left,
}
