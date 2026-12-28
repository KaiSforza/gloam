//! What a player can choose: every action of the game that a screen offers.

use gloam_core::map::NodeId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Boon(usize),
    Gold,
    /// Open the picker over the spoils to choose one of the cards on offer.
    RewardCards,
    /// Close that picker without choosing.
    CloseCards,
    /// Take the gold a relic offers instead of any of the cards.
    RewardGoldInstead,
    RewardCard(usize),
    /// Take the incense a fight dropped (it needs a free slot).
    RewardIncense,
    RewardRelic,
    /// Close the rewards screen and return to the map; unclaimed rewards stay
    /// available until the next room is entered.
    Proceed,
    /// Reopen unclaimed rewards.
    ReviewRewards,
    RestHeal,
    RestUpgrade,
    ShopRemoval,
    /// An option of an event room.
    EventOption(usize),
    Pick(usize),
    BackFromPick,
    BuyCard(usize),
    BuyRelic(usize),
    BuyIncense(usize),
    BuyGray(usize),
    Leave,
    /// The shop's cash register: nothing to do, but it prints a receipt.
    Register,
    NextAct,
    /// Record the won run and go back to the main menu.
    FinishRun,
    Quit,
    /// Quick Play: select or deselect a card of the pool.
    PoolToggle(usize),
    /// Quick Play: take the selected cards (0 to 3) and set out.
    PoolConfirm,
    /// Quick Play: take an offer of the free shop.
    TakeOffer(usize),
    // Main menu.
    StartRun,
    /// Start a Quick Play run (the same dialog as Start run).
    QuickPlay,
    /// Pick up the saved run.
    Continue,
    OpenLibrary,
    OpenHistory,
    /// The settings sub-menu.
    OpenSettings,
    /// Abandon the run (or leave the game-over screen) for the main menu.
    BackToMenu,
    /// Walk to a room of the map that can be entered now.
    EnterNode(NodeId),
    /// Walk back into the shop or rest site that was just left.
    ReturnToRoom,
    /// Leave a won or lost fight: the run takes the result (rewards, or the end).
    LeaveFight,
    /// Throw away the incense in `slot` (in a fight this is
    /// [`CombatCommand::DiscardIncense`]; outside one the run does it, a refusal is a
    /// notice).
    DropIncense(usize),
    /// An input to the fight in progress.
    Combat(CombatCommand),
}

/// What a player can do in a fight. Each calls the matching method of the fight's
/// [`CombatSession`](crate::combat_session::CombatSession).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatCommand {
    /// Highlight the card at this place in the hand.
    Select(usize),
    /// Play the card at this place (while discarding, discard it; while a card is being
    /// picked, pick it): the phase of the fight decides. A card aimed at an enemy asks
    /// for a target first.
    Play(usize),
    /// [`CombatCommand::Play`] for the highlighted card.
    PlaySelected,
    /// While aiming, move the highlight to this enemy (if it is alive).
    Target(usize),
    /// While aiming, play the card (or throw the incense) at the highlighted enemy.
    ConfirmTarget,
    EndTurn,
    /// Burn the incense in `slot`. One aimed at an enemy asks for a target first; with a
    /// `target` it is aimed and thrown at once.
    UseIncense {
        slot: usize,
        target: Option<usize>,
    },
    /// Pick a card of the hand while the game asks for one.
    PickCard(usize),
    /// Pick the incense in `slot` while the game asks for one.
    PickIncense(usize),
    /// Take the offered card at this place (0 to 2).
    ChooseOffered(usize),
    /// Discard the card at this place of the hand while the game asks for it.
    Discard(usize),
    /// Throw the incense in `slot` away unused.
    DiscardIncense(usize),
}
