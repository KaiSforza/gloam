//! What a player can choose: every action of the game that a screen offers.

use crate::session::{LibFocus, Overlay, Tip};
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
    /// Back out of the spoils (Esc): shut the card picker if it is open, else walk away
    /// from them as [`Command::Proceed`] does.
    CloseSpoils,
    /// Go back (the `r` key): on the map, reopen the spoils you skipped if there are any,
    /// else walk back into the room you left; after an act or a win, reopen the spoils.
    GoBack,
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
    /// Leave the game from inside a run: a win on the victory screen is kept.
    QuitGame,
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
    /// Close the settings.
    CloseSettings,
    /// Move this setting (its place in the list) to its next value.
    StepSetting(usize),
    /// Leave the run (saved, unless it is over) or the game-over screen for the main menu.
    BackToMenu,
    // The start-run dialog and the question before it.
    /// Choose who to play: the character at this place in the list.
    PickCharacter(usize),
    /// Fill the seed field with a fresh random seed.
    RandomSeed,
    /// Start typing a seed.
    EditSeed,
    /// Type this character into the seed field.
    SeedChar(char),
    /// Delete the last character of the seed field.
    SeedBackspace,
    /// Give up typing the seed; it stays as it was.
    CancelSeedEdit,
    /// Set the seed that was typed (it stays as it was if it is not a seed).
    CommitSeed,
    /// Begin the run with the character and seed chosen.
    Begin,
    /// Close the start-run dialog, the library or the history for the main menu.
    CloseScreen,
    /// Answer "throw away the saved run for a new one?".
    AnswerNewRun(bool),
    /// Look at a room of the map (or at none): the one the pointer or the cursor is on.
    PeekRoom(Option<NodeId>),
    /// The pointer rests on this (or on nothing): its popup shows.
    Tip(Option<Tip>),
    /// Look at this entry of a menu (or at none), to see what it gives or takes.
    Look(Option<usize>),
    /// Open the deck, piles or log viewer.
    OpenViewer(Overlay),
    /// Open the piles viewer at this pile.
    OpenPile(usize),
    CloseViewer,
    /// Show this pile (0 draw, 1 discard, 2 exhaust) in the piles viewer.
    ViewerTab(usize),
    /// Step the deck viewer's sort (0), type (1) or rarity (2).
    ViewerSort(usize),
    /// Show every card of the viewer upgraded, or as they are.
    ViewerUpgrades,
    /// Scroll the log this many lines back (negative: forward).
    ScrollLog(i32),
    /// The wheel, this many ticks down (negative: up), over a grid of cards: it scrolls the
    /// grid by text rows when the Scrolling option is Smooth, and does nothing otherwise.
    WheelGrid(i32),
    /// Open this tab of the library (its place in `LibTab::ALL`), from the top.
    LibraryTab(usize),
    /// Move the library's cursor this many entries down (negative: up), within the list.
    LibraryMove(i32),
    /// Look at this entry of the library's open tab.
    LibrarySelect(usize),
    /// Scroll the open entry's detail this many lines down (negative: up), where it is long.
    LibraryScroll(i32),
    /// Press this item of the library's filter column (its `index` in `FilterRow`).
    LibraryFilter(usize),
    /// Put every filter box of the library's open tab back to off.
    LibraryClearFilters,
    /// Show the library's cards upgraded, or as they are (the cards tab only).
    LibraryUpgraded,
    /// Give the keys to the filter column or back to the list (a tab without filters
    /// keeps them on the list).
    LibraryFocus(LibFocus),
    /// Move the highlight of the filter column this many items down (negative: up).
    LibraryFilterMove(i32),
    /// Highlight this item of the filter column, without pressing it.
    LibraryFilterLook(usize),
    /// The history's chips: 0 steps the sort, 1 the result, 2 starts typing a seed to find.
    HistoryChip(usize),
    /// Look at this run of the history.
    HistoryRow(usize),
    /// Move the look this many runs down (negative: up).
    HistoryMove(i32),
    /// Show every run again, newest first.
    HistoryClear,
    /// A character typed into the seed search.
    SearchChar(char),
    SearchBackspace,
    /// Stop typing the seed search.
    SearchDone,
    /// Give up the seed search: it is emptied and typing stops.
    SearchCancel,
    /// Open the menu over the incense in this slot.
    OpenIncense(usize),
    CloseIncense,
    /// Do this row of the menu over the incense in this slot.
    IncenseRow(usize, usize),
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
    /// Burn the incense in `slot` outside a fight, on the map, in a shop, at a rest site, an
    /// event or over the rewards, when it can be ([`gloam_core::incense::IncenseId::usable_out_of_combat`]).
    /// A refusal (not usable here, or nothing to heal) is a notice. In a fight it does nothing:
    /// that is [`CombatCommand::UseIncense`].
    BurnIncense(usize),
    /// An input to the fight in progress.
    Combat(CombatCommand),
}

/// What a player can do in a fight. Each calls the matching method of the fight's
/// [`CombatSession`](crate::combat_session::CombatSession).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatCommand {
    /// Highlight the card at this place in the hand.
    Select(usize),
    /// The pointer is over the card at this place: highlight it, unless an enemy is being
    /// aimed at or the fight is over.
    HoverCard(usize),
    /// The pointer is over the offered card at this place (it is clamped to the offer).
    HoverOffer(usize),
    /// The pointer is over nothing of the hand: the hand rests (unless aiming).
    HoverAway,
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
    /// While aiming, aim at this enemy (if it is alive) and play the card (or throw the
    /// incense) at it at once: a click on an enemy.
    AimAndConfirm(usize),
    /// Click yourself: plays the card waiting to be confirmed when it is one that does
    /// something to you (block, a power, a buff); otherwise nothing.
    ClickPlayer,
    /// Stop aiming.
    CancelTargeting,
    /// While aiming, move the highlight to the next (1) or previous (-1) living enemy.
    MoveTarget(i32),
    /// While choosing an offered card, move the highlight by this much.
    MoveOffer(i32),
    /// Move the highlight over the hand by this much.
    MoveSelection(i32),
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
