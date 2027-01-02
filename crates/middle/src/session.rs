//! The game application: everything a screen shows or a player does that is not drawing.

use crate::combat_session::CombatSession;
use crate::command::Command;
use crate::event::{GameEvent, UpgradedCard};
use crate::save::SavedRun;
use gloam_core::character::Character;
use gloam_core::event_room::PickKind;
use gloam_core::map::NodeId;
use gloam_core::quick_shop::OfferKind;
use gloam_core::run::{Room, Run, RunMode};
use gloam_core::score::{RunRecord, ScoreEntry};
use gloam_core::seed::Seed;

mod choose;
mod combat;
mod dialogs;
mod entries;
mod event;
mod heading;
mod history_screen;
mod incense;
mod library_screen;
mod map;
mod menu;
mod numbered;
mod overlay;
mod persist;
mod pick;
mod quick;
mod rewards;
mod shop;
mod tip;

pub use dialogs::{PickCancel, QuitDialog};
pub use heading::{HeadLine, Heading, ScoreTable, pick_title};
pub use history_screen::HistoryScreen;
pub use incense::{IncenseAct, IncenseTry};
pub use library_screen::{
    BoonParts, DetailLine, FilterRow, LibDetail, LibFocus, LibRow, LibTab, LibraryScreen,
    action_text, boon_line, boon_parts, cost_text, effect_notes, encounter_rooms, found_in,
    incense_note, move_text, relic_found_text,
};
pub use numbered::{
    AimError, Answer, Awaiting, IncenseUse, LineName, Outcome, PickWhat, PlayVerb, Refusal, Summary,
};
pub use overlay::{Overlay, Viewer};
pub use persist::{BEST_RUNS, SaveOp};
pub use tip::{Popup, Tip};

/// What the app is showing at the top level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Menu,
    /// Choosing who to play and the seed, before a run begins.
    NewRun,
    Library,
    History,
    Run,
}

/// The main menu's own state.
#[derive(Clone, Debug)]
pub struct MainMenu {
    /// The seed the next run will use.
    pub seed: Seed,
    /// Text being typed into the seed field, if it is being edited.
    pub editing: Option<String>,
    /// Who the next run is played as.
    pub character: gloam_core::character::Character,
    /// The next run is a Quick Play run.
    pub quick: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    /// The main menu.
    Title,
    /// The start-run dialog: character, seed, begin.
    NewRun,
    Library,
    History,
    GameOver,
    /// The third boss has fallen: the run is won.
    Victory,
    Combat,
    Ancient,
    Rewards,
    /// Quick Play: the pool of cards to take up to three from.
    QuickPool,
    Rest,
    Shop,
    /// Quick Play's free shop.
    QuickShop,
    Event,
    ActComplete,
    Map,
}

/// Choosing a card from the deck to remove.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    RestUpgrade,
    ShopRemoval,
    /// A card for an event option (index into the event's options).
    Event(usize),
    /// A card of the deck for a Quick Play shop offer (index into its offers).
    QuickOffer(usize),
    /// The card the Heirloom Locket makes Innate. It can't be put off: nothing else moves
    /// until a card is chosen.
    Innate,
}

/// What is on show and where the player is looking: none of it is needed to resume a run.
#[derive(Clone, Debug)]
pub struct Ui {
    /// How the grid of cards of a deck pick is scrolled (smooth scrolling).
    pub pick_grid: crate::scroll::Scroll,
    /// The deck card an upgrade is being previewed for.
    pub pick_preview: Option<usize>,
    /// The room of the map being looked at, if any.
    pub map_peek: Option<gloam_core::map::NodeId>,
    /// How the map is scrolled, by text rows (the map screen and the map viewer).
    pub map_scroll: crate::scroll::Scroll,
    /// What the pointer rests on (besides a card), to be told what it is.
    pub tip: Option<Tip>,
    /// The entry of the menu being looked at, which shows what it gives or takes.
    pub look: Option<usize>,
    /// The deck, piles and log viewers.
    pub viewer: Viewer,
    /// The run history screen.
    pub history: HistoryScreen,
    /// How many runs the screen showing the history lists at once (its scroll window).
    pub history_page: usize,
    /// The library screen.
    pub library: LibraryScreen,
    /// The slot of the incense whose menu is open.
    pub incense_menu: Option<usize>,
    /// Asking whether to throw away the saved run for a new one (main menu).
    pub confirm_new: bool,
}

impl Default for Ui {
    fn default() -> Ui {
        Ui {
            pick_grid: crate::scroll::Scroll::default(),
            pick_preview: None,
            map_peek: None,
            map_scroll: crate::scroll::Scroll::default(),
            tip: None,
            look: None,
            viewer: Viewer::default(),
            history: HistoryScreen::default(),
            history_page: Session::HISTORY_ROWS,
            library: LibraryScreen::default(),
            incense_menu: None,
            confirm_new: false,
        }
    }
}

/// The game, without a screen: the run, the fight in progress, and what is being chosen.
#[derive(Clone, Debug)]
pub struct Session {
    pub run: Run,
    pub combat: Option<CombatSession>,
    pub picking: Option<Pick>,
    /// Whether the rewards screen is showing. Closing it (to look at the map)
    /// doesn't forfeit anything; that only happens on entering the next room.
    pub rewards_open: bool,
    /// The card picker is open over the spoils.
    pub reward_cards_open: bool,
    /// Quick Play: the pool cards toggled so far, in the order they were picked.
    pub quick_selected: Vec<usize>,
    pub mode: Mode,
    /// The settings of the next run.
    pub menu: MainMenu,
    /// The options, which a front end may show over any screen.
    pub options: crate::options::Options,
    /// View state: nothing in it is needed to resume a run.
    pub ui: Ui,
    /// Wall-clock milliseconds spent in this run (stops when it ends).
    pub run_ms: u64,
    /// The run's result has been added to the score list.
    pub recorded: bool,
    /// The run as it was just before the current fight began. A fight is not
    /// saved part-way: resuming starts it again, with the same draws.
    pub checkpoint: Option<Run>,
    pub notice: Option<String>,
    /// What the last won fight's Debt cost, shown on its spoils screen. Not saved.
    pub debt_paid: Option<gloam_core::run::DebtPaid>,
    pub quit: bool,
    /// Whether the game can be quit at all. A web page cannot close itself, so the browser
    /// build turns this off: no screen offers Quit, and the quit commands do nothing.
    pub can_quit: bool,
    /// The run saved by an earlier session, offered by the main menu
    /// (loaded by the caller).
    pub resume: Option<SavedRun>,
    /// The best finished runs, highest first (loaded by the caller).
    pub scores: Vec<ScoreEntry>,
    /// Finished runs not yet written anywhere; the caller takes these.
    pub unsaved: Vec<RunRecord>,
    /// What to do about the saved run; the caller takes this.
    pending_save: Option<SaveOp>,
    /// A saved run may exist for this run (read at the start, or written or queued
    /// since): leaving the run clears it, and only then. Set by [`Session::queue_save`] and
    /// [`Session::load`], consumed by leaving the run.
    saved_on_disk: bool,
    /// The run history should be read (the caller does it).
    pub history_wanted: bool,
    /// Whether a run was ever started (so quitting can print its seed).
    pub run_started: bool,
    /// A fight or a pick began (see [`Session::take_top`]).
    top: bool,
    /// Counts what may have changed the run or the screen (not view state): a command that
    /// gave events, moved the screen or is not a look, a run begun, left or loaded.
    changes: u64,
    /// What `changes` was when [`Session::after_input`] last queued the saved run.
    queued_at: Option<u64>,
}

impl Session {
    /// A session on the main menu, with `seed` filled in for the next run.
    pub fn new(seed: Seed) -> Session {
        Session {
            run: Run::new(seed),
            combat: None,
            picking: None,
            rewards_open: false,
            reward_cards_open: false,
            quick_selected: Vec::new(),
            mode: Mode::Menu,
            menu: MainMenu {
                seed,
                editing: None,
                character: Character::default(),
                quick: false,
            },
            options: crate::options::Options::default(),
            ui: Ui::default(),
            run_ms: 0,
            recorded: false,
            checkpoint: None,
            notice: None,
            debt_paid: None,
            quit: false,
            can_quit: true,
            resume: None,
            scores: Vec::new(),
            unsaved: Vec::new(),
            pending_save: None,
            saved_on_disk: false,
            history_wanted: false,
            run_started: false,
            top: false,
            changes: 0,
            queued_at: None,
        }
    }

    /// Note that what is saved may have changed.
    pub(super) fn touch(&mut self) {
        self.changes = self.changes.wrapping_add(1);
    }

    pub fn screen(&self) -> Screen {
        match self.mode {
            Mode::Menu => return Screen::Title,
            Mode::NewRun => return Screen::NewRun,
            Mode::Library => return Screen::Library,
            Mode::History => return Screen::History,
            Mode::Run => {}
        }
        if self.run.dead && self.combat.is_none() {
            Screen::GameOver
        } else if self.combat.is_some() {
            Screen::Combat
        } else if !self.run.offers.is_empty() {
            Screen::Ancient
        } else if self.picking == Some(Pick::Innate) {
            // The Locket's card is picked from the deck like an event option's is: the
            // picker is all there is to see until it is done.
            Screen::Event
        } else if self.run.rewards.is_some() && self.rewards_open {
            Screen::Rewards
        } else if self.run.pool_pending() {
            Screen::QuickPool
        } else {
            match self.run.room {
                Some(Room::Rest) => Screen::Rest,
                Some(Room::Shop(_)) => Screen::Shop,
                Some(Room::QuickShop(_)) => Screen::QuickShop,
                Some(Room::Event(_)) => Screen::Event,
                _ if self.run.is_finished_victory() => Screen::Victory,
                _ if self.run.act_complete => Screen::ActComplete,
                _ => Screen::Map,
            }
        }
    }

    /// What the card being picked from the deck is for.
    pub fn pick_kind(&self) -> Option<PickKind> {
        match self.picking? {
            Pick::Innate => None,
            Pick::RestUpgrade => Some(PickKind::Upgrade),
            Pick::ShopRemoval => Some(PickKind::Remove),
            Pick::QuickOffer(offer) => match &self.run.room {
                Some(Room::QuickShop(shop)) => match shop.offers.get(offer)?.kind {
                    OfferKind::PickUpgrade => Some(PickKind::Upgrade),
                    _ => Some(PickKind::Remove),
                },
                _ => None,
            },
            Pick::Event(option) => self
                .run
                .event_options()
                .get(option)
                .and_then(|(o, _)| o.pick()),
        }
    }

    pub fn available_nodes(&self) -> Vec<NodeId> {
        self.run.available_nodes()
    }

    /// The run as it should be kept: a fight in progress counts as not yet
    /// begun.
    pub fn snapshot(&self) -> SavedRun {
        let run = match (&self.combat, &self.checkpoint) {
            (Some(_), Some(before)) => before.clone(),
            _ => self.run.clone(),
        };
        SavedRun::new(run, self.run_ms)
    }

    /// Count `ms` of play. The run's clock stops once it is over.
    pub fn add_play_time(&mut self, ms: u64) {
        if self.mode == Mode::Run && !matches!(self.screen(), Screen::GameOver | Screen::Victory) {
            self.run_ms += ms;
        }
    }

    /// Begin a fresh run with the menu's seed.
    pub fn start_run(&mut self) {
        let mode = if self.menu.quick {
            RunMode::Quick
        } else {
            RunMode::Normal
        };
        self.begin(Run::with_mode(self.menu.seed, self.menu.character, mode), 0);
    }

    /// Pick up the saved run, if there is one.
    pub fn continue_run(&mut self) {
        if let Some(saved) = self.resume.take() {
            self.begin(saved.run, saved.run_ms);
        }
    }

    /// Play `run`, which has been going for `run_ms` already. Any saved run
    /// is replaced by it.
    fn begin(&mut self, run: Run, run_ms: u64) {
        self.touch();
        self.resume = None;
        self.checkpoint = None;
        self.run_ms = run_ms;
        self.recorded = false;
        self.run_started = true;
        self.run = run;
        self.combat = None;
        self.debt_paid = None;
        self.picking = None;
        self.ui.pick_preview = None;
        // A new run's map, not where the last one was left.
        self.ui.map_scroll = crate::scroll::Scroll::default();
        self.rewards_open = self.run.rewards.is_some();
        self.quick_selected.clear();
        self.notice = None;
        self.menu.editing = None;
        self.mode = Mode::Run;
        self.sync();
    }

    /// Leave the run for the main menu. A run still going is kept, and Continue picks it up
    /// again; one that is over (won or lost) has nothing to resume, so its save goes. The
    /// seed stays in the seed field, so Start replays it; press `r` there for a new one.
    pub fn back_to_menu(&mut self) {
        self.touch();
        self.menu.seed = self.run.seed;
        self.menu.editing = None;
        if self.mode == Mode::Run && !matches!(self.screen(), Screen::GameOver | Screen::Victory) {
            let saved = self.snapshot();
            self.resume = Some(saved.clone());
            self.pending_save = Some(SaveOp::Write(Box::new(saved)));
            self.saved_on_disk = true;
        } else {
            self.resume = None;
            self.forget_saved_run();
        }
        self.combat = None;
        self.picking = None;
        self.ui.pick_preview = None;
        self.mode = Mode::Menu;
    }

    /// Start a fight when the run is standing in a fight room. True when a screen's
    /// highlight should go back to the top (a card pick or a fight just began).
    pub fn sync(&mut self) -> bool {
        let mut top = false;
        if self.mode != Mode::Run {
            return top;
        }
        if self.run.rewards.is_none() {
            self.rewards_open = false;
            // The spoils are left: their Debt line goes with them.
            self.debt_paid = None;
        }
        if self.combat.is_some() || self.run.dead || !self.run.offers.is_empty() {
            return top;
        }
        // The Heirloom Locket waits for a card.
        if self.run.innate_pending > 0 && self.picking.is_none() {
            self.picking = Some(Pick::Innate);
            self.ui.pick_preview = None;
            top = true;
        }
        if matches!(
            self.run.room,
            Some(Room::Fight) | Some(Room::Elite) | Some(Room::Boss)
        ) {
            let before = self.run.clone();
            if let Ok((combat, kind, enc)) = self.run.start_room_combat() {
                self.checkpoint = Some(before);
                self.debt_paid = None;
                let mut ui = CombatSession::new(combat, kind, enc);
                ui.pays_debt = self.run.mode != RunMode::Quick;
                self.combat = Some(ui);
                top = true;
            }
        }
        top
    }

    /// Do what the player chose and say what happened. Every command is done here but
    /// the settings menu (which is a screen's own state): that gives no events and is left
    /// to the caller.
    pub fn apply(&mut self, cmd: Command) -> Vec<GameEvent> {
        let fight = matches!(cmd, Command::Combat(_));
        let picking = self.picking;
        let screen = self.screen();
        let mut events = self.do_command(cmd);
        // Whatever the command upgraded outside a fight, once, after its own event.
        let upgraded = self.run.take_upgraded();
        if !upgraded.is_empty() && !fight {
            events.push(GameEvent::CardsUpgraded(
                upgraded
                    .into_iter()
                    .map(|u| {
                        let mut after = u.card;
                        after.upgraded = true;
                        UpgradedCard {
                            before: u.card,
                            after,
                            by: u.by,
                        }
                    })
                    .collect(),
            ));
        }
        // A fight (or a pick) that is now due starts without the caller asking.
        if self.sync() {
            self.top = true;
        }
        if !events.is_empty() || self.screen() != screen || !view_only(&cmd) {
            self.touch();
        }
        // A new pick starts at the top of its grid.
        if self.picking != picking {
            self.ui.pick_grid.reset();
        }
        events
    }

    /// Whether a fight or a pick began since the last call: a screen's highlight should go
    /// back to the top.
    pub fn take_top(&mut self) -> bool {
        std::mem::take(&mut self.top)
    }

    fn do_command(&mut self, cmd: Command) -> Vec<GameEvent> {
        match owner(&cmd) {
            Handler::Rewards => self.apply_rewards(cmd),
            Handler::Shop => self.apply_shop(cmd),
            Handler::Event => self.apply_event(cmd),
            Handler::Pick => self.apply_pick(cmd),
            Handler::Quick => self.apply_quick(cmd),
            Handler::Map => self.apply_map(cmd),
            Handler::Menu => self.apply_menu(cmd),
            Handler::Tip => self.apply_tip(cmd),
            Handler::Overlay => self.apply_overlay(cmd),
            Handler::History => self.apply_history(cmd),
            Handler::Library => self.apply_library(cmd),
            Handler::Combat => self.apply_combat(cmd),
            Handler::Upkeep => self.apply_upkeep(cmd),
        }
        .unwrap_or_default()
    }

    /// Hand the finished fight back to the run.
    pub fn finish_fight(&mut self) {
        self.touch();
        if let Some(ui) = self.combat.take() {
            if ui.is_over() {
                self.debt_paid = self.run.finish_combat(&ui.combat, ui.kind);
                self.rewards_open = self.run.rewards.is_some();
            } else {
                self.combat = Some(ui);
            }
        }
    }
}

/// A command that only moves what is shown or looked at (a tooltip, a scroll, a hover, a
/// viewer, the history or library screens). It never touches the run, so it does not ask for
/// a save unless it gives events or moves the screen. No wildcard arm: a new command must say.
fn view_only(cmd: &Command) -> bool {
    use Command as C;
    match cmd {
        C::Look(_)
        | C::Tip(_)
        | C::OpenIncense(_)
        | C::CloseIncense
        | C::PeekRoom(_)
        | C::OpenViewer(_)
        | C::OpenPile(_)
        | C::CloseViewer
        | C::ViewerTab(_)
        | C::ViewerSort(_)
        | C::ViewerUpgrades
        | C::ScrollLog(_)
        | C::WheelGrid(_)
        | C::HistoryChip(_)
        | C::HistoryRow(_)
        | C::HistoryMove(_)
        | C::HistoryClear
        | C::SearchChar(_)
        | C::SearchBackspace
        | C::SearchDone
        | C::SearchCancel
        | C::LibraryTab(_)
        | C::LibraryMove(_)
        | C::LibrarySelect(_)
        | C::LibraryScroll(_)
        | C::LibraryFilter(_)
        | C::LibraryClearFilters
        | C::LibraryUpgraded
        | C::LibraryFocus(_)
        | C::LibraryFilterMove(_)
        | C::LibraryFilterLook(_)
        // A fight's input works on the fight, which is not in the run until `LeaveFight`
        // (`finish_fight` bumps the counter itself): the save of a fight in progress is the
        // checkpoint taken before it, which no fight command can change. What a command
        // does that is seen (events) or moves the screen still asks for a save.
        | C::Combat(_) => true,
        C::Boon(_)
        | C::Gold
        | C::RewardCards
        | C::CloseCards
        | C::RewardGoldInstead
        | C::RewardCard(_)
        | C::RewardIncense
        | C::RewardRelic
        | C::Proceed
        | C::ReviewRewards
        | C::CloseSpoils
        | C::RestHeal
        | C::BuyCard(_)
        | C::BuyRelic(_)
        | C::BuyIncense(_)
        | C::BuyGray(_)
        | C::Leave
        | C::Register
        | C::EventOption(_)
        | C::RestUpgrade
        | C::ShopRemoval
        | C::Pick(_)
        | C::BackFromPick
        | C::PoolToggle(_)
        | C::PoolConfirm
        | C::TakeOffer(_)
        | C::EnterNode(_)
        | C::ReturnToRoom
        | C::GoBack
        | C::NextAct
        | C::Quit
        | C::QuitGame
        | C::StartRun
        | C::QuickPlay
        | C::Continue
        | C::BackToMenu
        | C::FinishRun
        | C::OpenSettings
        | C::CloseSettings
        | C::StepSetting(_)
        | C::PickCharacter(_)
        | C::RandomSeed
        | C::EditSeed
        | C::SeedChar(_)
        | C::SeedBackspace
        | C::CancelSeedEdit
        | C::CommitSeed
        | C::Begin
        | C::CloseScreen
        | C::AnswerNewRun(_)
        | C::OpenLibrary
        | C::OpenHistory
        | C::IncenseRow(..)
        | C::LeaveFight
        | C::DropIncense(_)
        | C::BurnIncense(_) => false,
    }
}

/// The `apply_*` function that does a command.
#[derive(Clone, Copy)]
enum Handler {
    Rewards,
    Shop,
    Event,
    Pick,
    Quick,
    Map,
    Menu,
    Tip,
    Overlay,
    History,
    Library,
    Combat,
    Upkeep,
}

/// Who does `cmd`. No wildcard arm: a new [`Command`] must be given a handler here.
fn owner(cmd: &Command) -> Handler {
    use Command as C;
    match cmd {
        C::Boon(_)
        | C::Gold
        | C::RewardCards
        | C::CloseCards
        | C::RewardGoldInstead
        | C::RewardCard(_)
        | C::RewardIncense
        | C::RewardRelic
        | C::Proceed
        | C::ReviewRewards
        | C::CloseSpoils => Handler::Rewards,
        C::RestHeal
        | C::BuyCard(_)
        | C::BuyRelic(_)
        | C::BuyIncense(_)
        | C::BuyGray(_)
        | C::Leave
        | C::Register => Handler::Shop,
        C::EventOption(_) => Handler::Event,
        C::RestUpgrade | C::ShopRemoval | C::Pick(_) | C::BackFromPick => Handler::Pick,
        C::PoolToggle(_) | C::PoolConfirm | C::TakeOffer(_) => Handler::Quick,
        C::PeekRoom(_) | C::EnterNode(_) | C::ReturnToRoom | C::GoBack | C::NextAct => Handler::Map,
        C::Quit
        | C::QuitGame
        | C::StartRun
        | C::QuickPlay
        | C::Continue
        | C::BackToMenu
        | C::FinishRun
        | C::OpenSettings
        | C::CloseSettings
        | C::StepSetting(_)
        | C::PickCharacter(_)
        | C::RandomSeed
        | C::EditSeed
        | C::SeedChar(_)
        | C::SeedBackspace
        | C::CancelSeedEdit
        | C::CommitSeed
        | C::Begin
        | C::CloseScreen
        | C::AnswerNewRun(_)
        | C::OpenLibrary
        | C::OpenHistory => Handler::Menu,
        C::Look(_) | C::Tip(_) | C::OpenIncense(_) | C::CloseIncense | C::IncenseRow(..) => {
            Handler::Tip
        }
        C::OpenViewer(_)
        | C::OpenPile(_)
        | C::CloseViewer
        | C::ViewerTab(_)
        | C::ViewerSort(_)
        | C::ViewerUpgrades
        | C::ScrollLog(_)
        | C::WheelGrid(_) => Handler::Overlay,
        C::HistoryChip(_)
        | C::HistoryRow(_)
        | C::HistoryMove(_)
        | C::HistoryClear
        | C::SearchChar(_)
        | C::SearchBackspace
        | C::SearchDone
        | C::SearchCancel => Handler::History,
        C::LibraryTab(_)
        | C::LibraryMove(_)
        | C::LibrarySelect(_)
        | C::LibraryScroll(_)
        | C::LibraryFilter(_)
        | C::LibraryClearFilters
        | C::LibraryUpgraded
        | C::LibraryFocus(_)
        | C::LibraryFilterMove(_)
        | C::LibraryFilterLook(_) => Handler::Library,
        C::Combat(_) => Handler::Combat,
        C::LeaveFight | C::DropIncense(_) | C::BurnIncense(_) => Handler::Upkeep,
    }
}
