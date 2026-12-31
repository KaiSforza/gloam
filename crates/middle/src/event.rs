//! What a command did, for a front end to show: the game state is already changed, this
//! says what happened so a screen can animate or announce it.

use crate::session::Mode;
use gloam_core::card::CardRef;
use gloam_core::map::NodeKind;
use gloam_core::relic::RelicId;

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

/// A deck card that was upgraded outside a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpgradedCard {
    /// The card as it was.
    pub before: CardRef,
    /// The card as it is now.
    pub after: CardRef,
    /// The relic that did it, if one did.
    pub by: Option<RelicId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameEvent {
    /// The command upgraded these deck cards (outside a fight), in the order it did. Comes
    /// after the command's own event.
    CardsUpgraded(Vec<UpgradedCard>),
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
    /// A room of the map was entered.
    Entered(NodeKind),
    /// The player walked back into the room they had left.
    Returned,
    /// The next act began.
    ActChanged,
    /// The main menu's New run needs a yes first: a saved run would be lost.
    AskNewRun,
    /// A run began again from the saved one.
    RunResumed,
    /// The run was given up (or ended) and the main menu is showing.
    LeftRun,
    /// The library or the history opened (the mode says which).
    Opened(Mode),
    /// An upgrade is only previewed so far: the deck card at this place is shown.
    PreviewShown(usize),
    /// Going back put the preview away; the card was at this place of the deck.
    PreviewCleared(usize),
    /// An incense was burned outside a fight and healed this much HP.
    IncenseBurned {
        id: gloam_core::incense::IncenseId,
        healed: i32,
    },
    /// What the fight's rules said while a combat command was done (also still queued in
    /// the fight for the animator).
    Combat(gloam_core::event::Event),
}
