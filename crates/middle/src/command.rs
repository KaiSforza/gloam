//! What a player can choose: every action of the game that a screen offers.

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
}
