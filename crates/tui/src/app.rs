//! Application state and input handling. Keyboard and mouse both end up as
//! the same few operations, so everything is reachable either way.

use crate::anim::{Anchor, Anchors, Anim, AnimSpeed, SchedCtx};
use crate::cardview::CardView;
use crate::combat_ui::CombatUi;
use crate::historyview::HistoryView;
use crate::icons;
use crate::libview::{
    self, CardFilter, EffectFilter, EnemyFilter, Filters, IncenseFilter, RelicFilter,
};
use crate::store::{RunSummary, SavedRun};
use crate::theme;
use gloam_core::ancient::{Gain, Tier};
use gloam_core::card::{CardId, CardRef};
use gloam_core::combat::Phase;
use gloam_core::enemy::EnemyKind;
use gloam_core::event_room::{Gain as EventGain, PickKind};
use gloam_core::incense::{IncenseId, SLOTS};
use gloam_core::map::NodeId;
use gloam_core::quick::{POOL_PICKS, SHOP_PICKS};
use gloam_core::quick_shop::{OfferKind, VITALITY};
use gloam_core::relic::RelicId;
use gloam_core::run::{REST_HEAL_PERCENT, Room, Run, RunError, RunMode};
use gloam_core::score::{RunRecord, Score, ScoreEntry, best, score_for};
use gloam_core::seed::Seed;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use ratatui::style::Color;

/// How long the pointer (or the keyboard selection) rests on a card before
/// its explanation appears.
pub const TIP_DELAY_MS: u64 = 600;

/// How long the options menu makes you wait for explanations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TipDelay {
    Short,
    #[default]
    Normal,
    Long,
}

impl TipDelay {
    pub const ALL: [TipDelay; 3] = [TipDelay::Short, TipDelay::Normal, TipDelay::Long];

    pub fn ms(self) -> u64 {
        match self {
            TipDelay::Short => 300,
            TipDelay::Normal => TIP_DELAY_MS,
            TipDelay::Long => 1000,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            TipDelay::Short => "Short",
            TipDelay::Normal => "Normal",
            TipDelay::Long => "Long",
        }
    }

    pub fn step(self, delta: i32) -> TipDelay {
        let i = Self::ALL.iter().position(|d| *d == self).unwrap_or(1) as i32;
        Self::ALL[(i + delta).rem_euclid(3) as usize]
    }
}

/// The three piles of cards in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PileKind {
    Draw,
    Discard,
    Exhaust,
}

/// A thing other than a card that explains itself when the mouse rests on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverTarget {
    Player,
    Mush,
    Enemy(usize),
    Relic(usize),
    Incense(usize),
    Energy,
    Pile(PileKind),
    EndTurn,
}

/// What can be done with an incense from its menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncenseAct {
    /// Burn it, or throw it (aimed at one enemy): in a fight, on your turn.
    Use,
    /// Use it again and keep it, when a card asks for an incense (Second Breath).
    Pick,
    /// Throw it away unused: any time but the enemies' turn.
    Discard,
    Back,
}

/// The open incense menu: which slot, and which row is highlighted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IncenseMenu {
    pub slot: usize,
    pub sel: usize,
}

/// The rows of the options menu.
pub const OPTION_ROWS: usize = 4;
pub const OPT_ANIM: usize = 0;
pub const OPT_TIPS: usize = 1;
pub const OPT_ABANDON: usize = 2;
pub const OPT_QUIT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipSource {
    Mouse,
    Keyboard,
}

/// A card being looked at, and since when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TipState {
    pub source: TipSource,
    /// The hand index, or the menu entry, being looked at.
    pub index: usize,
    pub since: u64,
}

/// What a screen region does when clicked or hovered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// A card in the combat hand.
    Card(usize),
    Enemy(usize),
    /// The player's own panel in combat.
    Player,
    /// Mush, the Witch's mushroom, in combat.
    Mush,
    EndTurn,
    /// An entry in a menu list.
    Choice(usize),
    /// An available node on the map (index into `available_nodes`).
    Node(usize),
    /// Any room on the map, to point at (it can't be clicked).
    MapNode(usize),
    /// Anywhere: used by the victory/defeat banner.
    Anywhere,
    /// One of the three piles in combat.
    Pile(PileKind),
    /// Your energy in combat.
    Energy,
    /// The aiming or discarding message in combat: it blocks what is under it.
    Message,
    /// One of the three cards an incense offers in combat.
    Offer(usize),
    /// The last lines of the combat log.
    Log,
    /// The deck count.
    Deck,
    /// "Unclaimed rewards" on the map.
    Rewards,
    /// A relic in the top bar.
    Relic(usize),
    /// An incense slot in the top bar.
    Incense(usize),
    /// A row of the incense menu.
    IncenseRow(usize),
    /// The Map button in the top bar.
    MapButton,
    /// "Go back in" on the map, after leaving a shop or rest site.
    Return,
    /// The gear that opens the options menu.
    Options,
    /// A row of the options menu.
    OptRow(usize),
    /// The buttons of the quit confirmation.
    ConfirmYes,
    ConfirmMenu,
    ConfirmNo,
    /// A tab of the library.
    LibTab(usize),
    /// An entry of the library (card, relic or enemy index).
    LibItem(usize),
    /// The library's back button.
    LibBack,
    /// The button that opens the selected ancient's whole picture.
    LibArt,
    /// A filter or sort chip above the cards: 0 sort, 1 type, 2 rarity.
    View(usize),
    /// A box or radio button of the library's filter column (index into its items).
    LibFilter(usize),
    /// A character's panel in the start-run dialog (index into `Character::ALL`).
    CharPick(usize),
    /// The start-run dialog's seed field.
    CharSeed,
    /// The start-run dialog's Begin button.
    CharBegin,
    /// The start-run dialog's Back button.
    CharBack,
    /// A run in the run history (index into the filtered list).
    HistRow(usize),
    /// A chip above the history: 0 sort, 1 result, 2 seed search.
    HistChip(usize),
    /// A card of Quick Play's pool (index into `Run::quick_pool`): a click toggles it.
    PoolCard(usize),
    /// Quick Play's pool Confirm button.
    PoolConfirm,
}

/// Which button of the quit dialog is highlighted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmSel {
    /// Quit the game.
    Yes,
    /// Abandon the run and go back to the main menu.
    Menu,
    /// Keep playing. The default, so a stray Enter is safe.
    No,
}

/// What the caller should do about the saved run.
#[derive(Clone, Debug)]
pub enum SaveOp {
    /// Keep this as the run in progress.
    Write(Box<SavedRun>),
    /// There is no run in progress any more (it ended or was abandoned).
    Clear,
}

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

pub const LIB_COLS: usize = 7;
pub const LIB_ROWS: usize = 2;
/// Columns of Quick Play's card pool grid.
pub const POOL_COLS: usize = 5;
/// Cards across in the library, which has a filter column beside them.
pub const LIB_CARD_COLS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibTab {
    Cards,
    Relics,
    Enemies,
    Ancients,
    Characters,
    Incense,
    Effects,
}

impl LibTab {
    pub const ALL: [LibTab; 7] = [
        LibTab::Cards,
        LibTab::Relics,
        LibTab::Enemies,
        LibTab::Ancients,
        LibTab::Characters,
        LibTab::Incense,
        LibTab::Effects,
    ];

    pub fn name(self) -> &'static str {
        match self {
            LibTab::Cards => "Cards",
            LibTab::Relics => "Relics",
            LibTab::Enemies => "Enemies",
            LibTab::Ancients => "Ancients",
            LibTab::Characters => "Characters",
            LibTab::Incense => "Incense",
            LibTab::Effects => "Effects",
        }
    }

    pub fn len(self) -> usize {
        match self {
            LibTab::Cards => CardId::ALL.len(),
            LibTab::Relics => RelicId::ALL.len(),
            LibTab::Enemies => EnemyKind::ALL.len(),
            LibTab::Ancients => gloam_core::ancient::Ancient::ALL.len(),
            LibTab::Characters => gloam_core::character::Character::ALL.len(),
            LibTab::Incense => gloam_core::incense::IncenseId::ALL.len(),
            LibTab::Effects => crate::libview::EffectItem::all().len(),
        }
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
}

/// The library browser's state.
#[derive(Clone, Copy, Debug)]
pub struct LibraryState {
    pub tab: LibTab,
    pub cursor: usize,
    /// First visible row of the card grid.
    pub scroll: usize,
    /// Show cards in their upgraded form.
    pub upgraded: bool,
    /// How the cards are filtered and sorted.
    pub cards: CardFilter,
    /// Which relics are shown.
    pub relics: RelicFilter,
    /// Which enemies are shown, and in what order.
    pub enemies: EnemyFilter,
    /// Which incense are shown.
    pub incense: IncenseFilter,
    /// Which statuses and card words are shown.
    pub effects: EffectFilter,
    /// Whether the keys move in the list or in the filter column.
    pub focus: LibFocus,
    /// The highlighted item of the filter column (index into [`libview::items`]).
    pub filter_cursor: usize,
    /// The selected ancient's whole picture is showing, full screen.
    pub art: bool,
    /// The entry a click last chose; a second click on it does more (opens the picture).
    /// Pointing alone never sets it.
    pub picked: Option<usize>,
    /// The first row a one-line list shows. It moves only when the highlight leaves the rows
    /// in view, so pointing at a row never scrolls the list under the pointer.
    pub list_top: usize,
}

/// Which part of the library the keys act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibFocus {
    List,
    Filters,
}

/// How many runs the history lists at once.
pub const HISTORY_ROWS: usize = 28;

/// The run history's state.
#[derive(Clone, Debug, Default)]
pub struct HistoryState {
    /// Every finished run, newest first, as the database has them.
    pub rows: Vec<RunSummary>,
    pub view: HistoryView,
    /// Index into the filtered list.
    pub cursor: usize,
    /// First visible row.
    pub scroll: usize,
    /// The seed search is being typed.
    pub searching: bool,
}

/// What the viewer opened with `d` or `p` shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    /// Your whole deck.
    Deck,
    /// Draw, discard and exhaust piles (combat only).
    Piles,
    /// The act map, to look at (not to walk).
    Map,
    /// Everything that has happened this fight (combat only).
    Log,
}

#[derive(Clone, Copy, Debug)]
pub struct HitRegion {
    pub rect: Rect,
    pub hit: Hit,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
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

/// What a menu entry gives or takes, shown beside it when it is looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preview {
    Card(CardRef),
    Relic(RelicId),
    /// Anything else an event option gives: gold, healing, a card to work on, a fight,
    /// a relic that isn't picked yet.
    Note(EventGain),
}

impl Preview {
    /// What a boon gives (or, for removals, takes), if it is a card or relic.
    pub fn of_gain(gain: Gain) -> Option<Preview> {
        match gain {
            Gain::GainCard(id) | Gain::RemoveCards { card: id, .. } => {
                Some(Preview::Card(CardRef::new(id)))
            }
            Gain::Relic(r) => Some(Preview::Relic(r)),
            _ => None,
        }
    }

    /// What an event option gives: the card itself for a card, a note for the rest.
    pub fn of_event_gain(gain: EventGain) -> Preview {
        match gain {
            EventGain::Card(id) => Preview::Card(CardRef::new(id)),
            other => Preview::Note(other),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub choice: Choice,
    /// What it gives or takes, shown beside it when it is looked at.
    pub previews: Vec<Preview>,
    pub title: String,
    pub detail: String,
    pub price: Option<i32>,
    pub enabled: bool,
    /// Why it can't be chosen right now, when it is not the price.
    pub why_not: Option<&'static str>,
    pub color: Color,
    /// A color for the title's first character (an icon), when it has its own.
    pub icon_color: Option<Color>,
}

impl Entry {
    /// A reward card, an incense for sale, or anything with a card or relic to show beside it.
    pub fn explains_itself(&self) -> bool {
        matches!(
            self.choice,
            Choice::RewardCard(_) | Choice::ShopRemoval | Choice::Register | Choice::BuyIncense(_)
        ) || !self.previews.is_empty()
    }

    fn new(choice: Choice, title: impl Into<String>, detail: impl Into<String>) -> Entry {
        Entry {
            choice,
            previews: Vec::new(),
            title: title.into(),
            detail: detail.into(),
            price: None,
            enabled: true,
            why_not: None,
            color: theme::TEXT,
            icon_color: None,
        }
    }

    fn icon_color(mut self, color: Color) -> Entry {
        self.icon_color = Some(color);
        self
    }

    fn preview(mut self, preview: Option<Preview>) -> Entry {
        self.previews = preview.into_iter().collect();
        self
    }

    fn previews(mut self, previews: Vec<Preview>) -> Entry {
        self.previews = previews;
        self
    }

    fn color(mut self, color: Color) -> Entry {
        self.color = color;
        self
    }

    fn price(mut self, price: i32) -> Entry {
        self.price = Some(price);
        self
    }

    fn enabled(mut self, enabled: bool) -> Entry {
        self.enabled = enabled;
        self
    }

    /// Turn it off, saying why.
    fn disabled_because(mut self, why: &'static str) -> Entry {
        self.enabled = false;
        self.why_not = Some(why);
        self
    }
}

pub fn run_error_text(e: RunError) -> &'static str {
    match e {
        RunError::BoonPending => "Choose a boon first.",
        RunError::InnatePending => "Choose a card for the Heirloom Locket first.",
        RunError::NoBoonPending => "There is nothing to choose.",
        RunError::RewardsPending => "Claim or leave your rewards first.",
        RunError::NothingToClaim => "That is already taken.",
        RunError::BadChoice => "No such choice.",
        RunError::RunOver => "The run is over.",
        RunError::ActNotComplete => "The boss still lives.",
        RunError::NotAvailable => "You can't reach that yet.",
        RunError::RoomPending => "Finish this room first.",
        RunError::WrongRoom => "Not here.",
        RunError::NotEnoughGold => "Not enough gold.",
        RunError::AlreadySold => "Already sold.",
        RunError::AlreadyUpgraded => "That card is already upgraded.",
        RunError::CannotHeal => "The Chalice of Rot forbids healing.",
        RunError::Eternal => "An Eternal card can't leave your deck.",
        RunError::Unavailable => "You can't do that right now.",
        RunError::NeedsCard => "Choose a card first.",
        RunError::IncenseFull => "Your incense is full: discard one first.",
        RunError::NoIncense => "There is no incense there.",
        RunError::PoolPending => "Choose your cards from the pool first.",
        RunError::NoPoolPending => "There is no card pool to pick from.",
        RunError::TooManyPicks => "You may take at most 3 cards.",
        RunError::NoQuickShop => "There is no shop here.",
        RunError::OfferTaken => "That offer is already taken.",
        RunError::ShopFull => "You have taken all three offers.",
    }
}

pub struct App {
    pub run: Run,
    pub combat: Option<CombatUi>,
    /// Highlighted entry (menus) or available node (map).
    pub cursor: usize,
    pub picking: Option<Pick>,
    /// Deck / pile viewer.
    pub overlay: Option<Overlay>,
    /// The card being looked at in the deck / piles viewer.
    /// How the deck viewer is filtered and sorted.
    pub deck_view: CardView,
    pub history: HistoryState,
    /// The run history should be read from the database (the caller does it).
    pub history_wanted: bool,
    /// The map room the pointer is over.
    pub map_hover: Option<usize>,
    pub overlay_cursor: usize,
    /// The pile showing in the piles viewer (draw, discard, exhaust).
    pub overlay_tab: usize,
    /// How many lines the combat log is scrolled back from the newest.
    pub log_scroll: usize,
    /// The deck card an upgrade is being previewed for.
    pub pick_preview: Option<usize>,
    /// The deck / piles viewer shows every card upgraded.
    pub show_upgrades: bool,
    /// Whether the rewards screen is showing. Closing it (to look at the map)
    /// doesn't forfeit anything; that only happens on entering the next room.
    pub rewards_open: bool,
    /// The card picker is open over the spoils.
    pub reward_cards_open: bool,
    /// Quick Play: the pool cards toggled so far, in the order they were picked.
    pub quick_selected: Vec<usize>,
    pub notice: Option<String>,
    /// Asking whether to quit. Nothing else reacts while this is open.
    pub confirm_quit: bool,
    /// The menu over one incense slot: burn or throw it, or discard it.
    pub incense_menu: Option<IncenseMenu>,
    /// Which button of the quit dialog is highlighted (starts on No).
    pub confirm_sel: ConfirmSel,
    /// Asking whether to throw away the saved run for a new one (main menu).
    pub confirm_new: bool,
    /// Regions registered by the last draw, for mouse input.
    pub hits: Vec<HitRegion>,
    pub quit: bool,
    pub mode: Mode,
    pub menu: MainMenu,
    pub library: LibraryState,
    /// Whether a run was ever started (so quitting can print its seed).
    pub run_started: bool,
    /// Animation state. Off unless switched on, so tests see final states.
    pub anim: Anim,
    /// Where things were on screen in the last frame.
    pub anchors: Anchors,
    /// The last finished frame, for wiping from it to the next screen.
    pub prev_frame: Option<ratatui::buffer::Buffer>,
    pub last_key: Option<(u8, Screen)>,
    /// An offer the ancient is taking (with the clock when it began): they plant
    /// their staff first, then it happens.
    pub flourish: Option<(Choice, u64)>,
    /// The offer last looked at on the ancient's screen, and since when.
    pub glance: (usize, u64),
    /// Milliseconds since the app started, from `tick`.
    pub clock: u64,
    /// The card whose explanation is waiting to appear, or showing.
    pub tip: Option<TipState>,
    /// An enemy or relic the mouse is resting on, and since when.
    pub hover: Option<(HoverTarget, u64)>,
    /// How long explanations take to appear.
    pub tip_delay: TipDelay,
    /// Wall-clock milliseconds spent in this run (stops when it ends).
    pub run_ms: u64,
    /// The run's result has been added to the score list.
    pub recorded: bool,
    /// The best finished runs, highest first (loaded by the caller).
    pub scores: Vec<ScoreEntry>,
    /// Finished runs not yet written anywhere; the caller drains these.
    pub unsaved: Vec<RunRecord>,
    /// The options menu, with its highlighted row, while it is open.
    pub options: Option<usize>,
    /// The run saved by an earlier session, offered by the main menu
    /// (loaded by the caller).
    pub resume: Option<SavedRun>,
    /// What to do about the saved run; the caller drains this.
    pub pending_save: Option<SaveOp>,
    /// The run as it was just before the current fight began. A fight is not
    /// saved part-way: resuming starts it again, with the same draws.
    checkpoint: Option<Run>,
}

impl App {
    /// An app already inside a run for `seed`.
    pub fn new(seed: Seed) -> App {
        let mut app = App::main_menu(seed);
        app.start_run();
        app
    }

    /// An app on the main menu, with `seed` filled in for the next run.
    pub fn main_menu(seed: Seed) -> App {
        App {
            run: Run::new(seed),
            combat: None,
            cursor: 0,
            picking: None,
            overlay: None,
            overlay_cursor: 0,
            overlay_tab: 0,
            log_scroll: 0,
            pick_preview: None,
            show_upgrades: false,
            rewards_open: false,
            reward_cards_open: false,
            quick_selected: Vec::new(),
            notice: None,
            confirm_quit: false,
            incense_menu: None,
            confirm_sel: ConfirmSel::No,
            confirm_new: false,
            hits: Vec::new(),
            quit: false,
            mode: Mode::Menu,
            menu: MainMenu {
                seed,
                editing: None,
                character: gloam_core::character::Character::default(),
                quick: false,
            },
            library: LibraryState {
                tab: LibTab::Cards,
                cursor: 0,
                scroll: 0,
                upgraded: false,
                cards: CardFilter::default(),
                relics: RelicFilter::default(),
                enemies: EnemyFilter::default(),
                incense: IncenseFilter::default(),
                effects: EffectFilter::default(),
                focus: LibFocus::List,
                filter_cursor: 0,
                art: false,
                picked: None,
                list_top: 0,
            },
            deck_view: CardView::default(),
            history: HistoryState::default(),
            history_wanted: false,
            map_hover: None,
            run_started: false,
            anim: Anim::default(),
            anchors: Anchors::default(),
            prev_frame: None,
            last_key: None,
            flourish: None,
            glance: (0, 0),
            clock: 0,
            tip: None,
            hover: None,
            tip_delay: TipDelay::default(),
            run_ms: 0,
            recorded: false,
            scores: Vec::new(),
            unsaved: Vec::new(),
            options: None,
            resume: None,
            pending_save: None,
            checkpoint: None,
        }
    }

    // ---- card explanations -----------------------------------------------

    /// The card the keyboard (or the mouse, which moves the same selection)
    /// is on, if this screen has cards to explain.
    fn selected_card_index(&self) -> Option<usize> {
        match self.screen() {
            Screen::Combat => self
                .combat
                .as_ref()
                .filter(|ui| !ui.combat.hand.is_empty())
                .map(|ui| ui.selected),
            _ => self
                .entries()
                .get(self.cursor)
                .and_then(|e| e.explains_itself().then_some(self.cursor)),
        }
    }

    /// The card under the pointer, if any.
    fn card_under(&self, x: u16, y: u16) -> Option<usize> {
        match (self.hit_at(x, y)?, self.screen()) {
            (Hit::Card(i), Screen::Combat) => Some(i),
            (Hit::Choice(i), s) if s != Screen::Combat => self
                .entries()
                .get(i)
                .and_then(|e| e.explains_itself().then_some(i)),
            _ => None,
        }
    }

    /// Whether the explanation for card `index` should be showing: it has
    /// been looked at, without interruption, for [`TIP_DELAY_MS`].
    pub fn tip_ready(&self, index: usize) -> bool {
        self.tip
            .is_some_and(|t| t.index == index && self.clock >= t.since + self.tip_delay.ms())
            && self.hover.is_none()
            && !self.menus_open()
    }

    /// Something modal is on top, so nothing underneath explains itself.
    fn menus_open(&self) -> bool {
        self.options.is_some()
            || self.confirm_quit
            || self.overlay.is_some()
            || self.incense_menu.is_some()
    }

    // ---- incense --------------------------------------------------------

    /// The incense held now: in a fight, the fight's (what has been used there is gone
    /// even though the run hears of it only when the fight is over).
    pub fn incense_held(&self) -> [Option<IncenseId>; SLOTS] {
        match &self.combat {
            Some(ui) => ui.combat.incense,
            None => self.run.incense,
        }
    }

    /// Whether the enemies, or the end of the fight, stop an incense being touched.
    fn incense_locked(&self) -> bool {
        self.combat.as_ref().is_some_and(|ui| {
            !matches!(
                ui.combat.phase,
                Phase::PlayerTurn | Phase::Discarding { .. }
            )
        })
    }

    /// The rows of the menu over the incense in `slot`: what it says, what it does, and
    /// whether it can be done now.
    pub fn incense_rows(&self, slot: usize) -> Vec<(IncenseAct, String, bool)> {
        let Some(id) = self.incense_held().get(slot).copied().flatten() else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        if let Some(ui) = &self.combat {
            if ui.combat.phase == Phase::PickingIncense {
                let ready = id.reach() != gloam_core::incense::Reach::Ally;
                rows.push((IncenseAct::Pick, "Pick".to_string(), ready));
            } else {
                let ready = ui.combat.phase == Phase::PlayerTurn
                    && (id.reach() != gloam_core::incense::Reach::Ally
                        || ui.combat.mush().is_some());
                rows.push((IncenseAct::Use, id.verb().to_string(), ready));
            }
        }
        rows.push((
            IncenseAct::Discard,
            "Discard".to_string(),
            !self.incense_locked(),
        ));
        rows.push((IncenseAct::Back, "Back".to_string(), true));
        rows
    }

    /// Open the menu over an incense slot, if there is something in it.
    pub fn open_incense_menu(&mut self, slot: usize) {
        if self.incense_held().get(slot).copied().flatten().is_none() {
            return;
        }
        if let Some(ui) = self.combat.as_mut() {
            ui.cancel_targeting();
        }
        self.hover = None;
        self.incense_menu = Some(IncenseMenu { slot, sel: 0 });
    }

    fn move_incense_menu(&mut self, delta: i32) {
        let Some(m) = self.incense_menu else { return };
        let len = self.incense_rows(m.slot).len() as i32;
        if len > 0 {
            self.incense_menu = Some(IncenseMenu {
                sel: (m.sel as i32 + delta).clamp(0, len - 1) as usize,
                ..m
            });
        }
    }

    /// Do what row `row` of the open menu says.
    fn pick_incense_row(&mut self, row: usize) {
        let Some(m) = self.incense_menu else { return };
        let rows = self.incense_rows(m.slot);
        let Some((act, _, enabled)) = rows.get(row).cloned() else {
            return;
        };
        if !enabled {
            self.notice = Some("You can't do that right now.".to_string());
            return;
        }
        self.incense_menu = None;
        match act {
            IncenseAct::Back => {}
            IncenseAct::Use => {
                if let Some(ui) = self.combat.as_mut() {
                    ui.use_incense(m.slot);
                }
            }
            IncenseAct::Pick => {
                if let Some(ui) = self.combat.as_mut() {
                    ui.pick_incense(m.slot);
                }
            }
            IncenseAct::Discard => match self.combat.as_mut() {
                Some(ui) => ui.discard_incense(m.slot),
                None => {
                    if let Err(e) = self.run.discard_incense(m.slot) {
                        self.notice = Some(run_error_text(e).to_string());
                    }
                }
            },
        }
    }

    fn on_incense_key(&mut self, code: KeyCode) {
        let Some(m) = self.incense_menu else { return };
        let rows = self.incense_rows(m.slot);
        match code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Backspace => self.incense_menu = None,
            KeyCode::Up | KeyCode::Char('k') => self.move_incense_menu(-1),
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => self.move_incense_menu(1),
            KeyCode::Enter | KeyCode::Char(' ') => self.pick_incense_row(m.sel),
            // The first letter of a row does it.
            KeyCode::Char(c) => {
                if let Some(i) = rows
                    .iter()
                    .position(|(_, label, _)| label.to_lowercase().starts_with(c))
                {
                    self.pick_incense_row(i);
                }
            }
            _ => {}
        }
    }

    fn on_incense_mouse(&mut self, m: MouseEvent) {
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                if let Some(Hit::IncenseRow(i)) = self.hit_at(m.column, m.row)
                    && let Some(menu) = self.incense_menu
                {
                    self.incense_menu = Some(IncenseMenu { sel: i, ..menu });
                }
            }
            MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                Some(Hit::IncenseRow(i)) => self.pick_incense_row(i),
                _ => self.incense_menu = None,
            },
            MouseEventKind::Down(MouseButton::Right) => self.incense_menu = None,
            _ => {}
        }
    }

    /// The enemy or relic that has been looked at long enough to explain.
    pub fn hover_ready(&self) -> Option<HoverTarget> {
        let (target, since) = self.hover?;
        (self.clock >= since + self.tip_delay.ms() && !self.menus_open()).then_some(target)
    }

    fn hover_target_at(&self, x: u16, y: u16) -> Option<HoverTarget> {
        match self.hit_at(x, y)? {
            Hit::Enemy(i)
                if self
                    .combat
                    .as_ref()
                    .is_some_and(|ui| ui.targeting.is_none()) =>
            {
                Some(HoverTarget::Enemy(i))
            }
            Hit::Player => Some(HoverTarget::Player),
            Hit::Mush => Some(HoverTarget::Mush),
            Hit::Relic(i) => Some(HoverTarget::Relic(i)),
            Hit::Incense(i) => Some(HoverTarget::Incense(i)),
            Hit::Energy => Some(HoverTarget::Energy),
            Hit::Pile(kind) => Some(HoverTarget::Pile(kind)),
            Hit::EndTurn => Some(HoverTarget::EndTurn),
            _ => None,
        }
    }

    /// Track what is being looked at. Moving the mouse onto a card starts the
    /// wait; moving it off (or onto another card) starts over. Keys restart
    /// it for whichever card they leave selected.
    fn update_tip(&mut self, event: &Event) {
        // Enemies and relics only explain themselves to the mouse.
        match event {
            Event::Mouse(m)
                if matches!(m.kind, MouseEventKind::Moved | MouseEventKind::Drag(_)) =>
            {
                match self.hover_target_at(m.column, m.row) {
                    Some(t) if self.hover.is_some_and(|(h, _)| h == t) => {}
                    Some(t) => self.hover = Some((t, self.clock)),
                    None => self.hover = None,
                }
            }
            Event::Key(_) | Event::Mouse(_) => self.hover = None,
            _ => {}
        }
        let state = |source, index| TipState {
            source,
            index,
            since: self.clock,
        };
        match event {
            Event::Key(k) if k.kind == KeyEventKind::Press => {
                self.tip = match self.selected_card_index() {
                    Some(i) => match self.tip {
                        Some(t) if t.source == TipSource::Keyboard && t.index == i => Some(t),
                        _ => Some(state(TipSource::Keyboard, i)),
                    },
                    None => None,
                };
            }
            Event::Mouse(m) => match m.kind {
                MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                    match self.card_under(m.column, m.row) {
                        Some(i) => {
                            let same = self
                                .tip
                                .is_some_and(|t| t.source == TipSource::Mouse && t.index == i);
                            if !same {
                                self.tip = Some(state(TipSource::Mouse, i));
                            }
                        }
                        None => {
                            if self.tip.is_some_and(|t| t.source == TipSource::Mouse) {
                                self.tip = None;
                            }
                        }
                    }
                }
                MouseEventKind::Down(_) => {
                    self.tip = self
                        .card_under(m.column, m.row)
                        .map(|i| state(TipSource::Mouse, i));
                }
                _ => {}
            },
            _ => {}
        }
        if self.selected_card_index().is_none() {
            self.tip = None;
        }
    }

    // ---- animation -----------------------------------------------------

    pub fn set_anim_speed(&mut self, speed: AnimSpeed) {
        self.anim.set_speed(speed);
        self.prev_frame = None;
    }

    /// Advance animations by `dt_ms`.
    pub fn tick(&mut self, dt_ms: u64) {
        self.clock += dt_ms;
        // The run's clock stops once it is over.
        if self.mode == Mode::Run && !matches!(self.screen(), Screen::GameOver | Screen::Victory) {
            self.run_ms += dt_ms;
        }
        self.anim.tick(dt_ms, &self.anchors);
        if self
            .flourish
            .is_some_and(|(_, t0)| self.clock.saturating_sub(t0) >= crate::view::PLANT_MS)
        {
            self.finish_flourish();
        }
    }

    /// Something is moving, so the screen should redraw quickly. The ancient is
    /// always moving a little: blinking, breathing, smoking.
    pub fn animating(&self) -> bool {
        self.anim.busy()
            || (self.anim.enabled() && self.mode == Mode::Run && self.screen() == Screen::Ancient)
            || (self.anim.enabled() && self.mode == Mode::Library && self.library.art)
    }

    /// The ancient has planted their staff: now the offer is taken.
    fn finish_flourish(&mut self) {
        let Some((choice, _)) = self.flourish.take() else {
            return;
        };
        self.activate_now(choice);
        self.sync();
        self.record_if_ended();
        self.queue_save();
        self.flush_anim();
    }

    /// Hand the fight's new events to the animator.
    fn flush_anim(&mut self) {
        let Some(ui) = self.combat.as_mut() else {
            return;
        };
        let events = ui.take_events();
        if events.is_empty() || !self.anim.enabled() {
            return;
        }
        let kinds: Vec<_> = ui.combat.enemies.iter().map(|e| e.kind).collect();
        let blocks: Vec<i32> = ui.combat.enemies.iter().map(|e| e.block).collect();
        let ctx = SchedCtx {
            anchors: &self.anchors,
            hand: &ui.combat.hand,
            draw: &ui.combat.draw,
            kinds: &kinds,
            player_block: ui.combat.player.block,
            enemy_blocks: &blocks,
        };
        self.anim.schedule_combat(&events, &ctx);
    }

    // ---- scoring ----------------------------------------------------------

    /// The run's score as it stands, with the time it took.
    pub fn score(&self) -> Score {
        score_for(
            &self.run.stats,
            self.run.won,
            self.run.hp,
            self.run_ms / 1000,
            self.run.bosses_to_win(),
        )
    }

    /// Add the run's result to the score list, once.
    fn record_run(&mut self) {
        if self.recorded || !self.run_started {
            return;
        }
        self.recorded = true;
        let record = self.run.record(self.run_ms / 1000);
        self.add_score(record.entry.clone());
        self.unsaved.push(record);
    }

    /// Put an entry in the best-scores list (also used to load saved ones).
    pub fn add_score(&mut self, entry: ScoreEntry) {
        let mut all = std::mem::take(&mut self.scores);
        all.push(entry);
        self.scores = best(all, 5);
    }

    /// Call when the game is closing: a win on the victory screen is kept
    /// however you leave.
    pub fn on_exit(&mut self) {
        if self.mode == Mode::Run && self.screen() == Screen::Victory {
            self.record_run();
        }
        // Leave the time played up to date.
        self.queue_save();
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

    /// Note that the saved run should follow the one being played, or go
    /// when it is over.
    fn queue_save(&mut self) {
        if self.mode != Mode::Run {
            return;
        }
        self.pending_save = Some(match self.screen() {
            Screen::GameOver | Screen::Victory => SaveOp::Clear,
            _ => SaveOp::Write(Box::new(self.snapshot())),
        });
    }

    /// A death or a finished victory has not been recorded yet: record it.
    fn record_if_ended(&mut self) {
        if matches!(self.screen(), Screen::GameOver | Screen::Victory) && self.mode == Mode::Run {
            // A victory is recorded when you finish; dying records at once.
            if self.screen() == Screen::GameOver {
                self.record_run();
            }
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
        self.resume = None;
        self.checkpoint = None;
        self.run_ms = run_ms;
        self.recorded = false;
        self.run = run;
        self.combat = None;
        self.cursor = 0;
        self.picking = None;
        self.pick_preview = None;
        self.overlay = None;
        self.rewards_open = self.run.rewards.is_some();
        self.quick_selected.clear();
        self.notice = None;
        self.confirm_quit = false;
        self.confirm_sel = ConfirmSel::No;
        self.options = None;
        self.incense_menu = None;
        self.hover = None;
        self.menu.editing = None;
        self.mode = Mode::Run;
        self.run_started = true;
        self.sync();
    }

    /// Abandon the current run. Its seed stays in the seed field, so Start
    /// replays it; press `r` there for a new one.
    pub fn back_to_menu(&mut self) {
        // Leaving the victory screen any way at all keeps the win.
        if self.screen() == Screen::Victory {
            self.record_run();
        }
        self.menu.seed = self.run.seed;
        self.menu.editing = None;
        // Abandoned, finished or lost: there is nothing to resume.
        self.resume = None;
        self.pending_save = Some(SaveOp::Clear);
        self.combat = None;
        self.picking = None;
        self.pick_preview = None;
        self.overlay = None;
        self.confirm_quit = false;
        self.confirm_sel = ConfirmSel::No;
        self.options = None;
        self.incense_menu = None;
        self.hover = None;
        self.cursor = 0;
        self.mode = Mode::Menu;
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

    /// Start a fight when the run is standing in a fight room.
    fn sync(&mut self) {
        if self.mode != Mode::Run {
            return;
        }
        if self.run.rewards.is_none() {
            self.rewards_open = false;
        }
        if self.combat.is_some() || self.run.dead || !self.run.offers.is_empty() {
            return;
        }
        // The Heirloom Locket waits for a card.
        if self.run.innate_pending > 0 && self.picking.is_none() {
            self.picking = Some(Pick::Innate);
            self.pick_preview = None;
            self.cursor = 0;
        }
        if matches!(
            self.run.room,
            Some(Room::Fight) | Some(Room::Elite) | Some(Room::Boss)
        ) {
            let before = self.run.clone();
            if let Ok((combat, kind, enc)) = self.run.start_room_combat() {
                self.checkpoint = Some(before);
                self.combat = Some(CombatUi::new(combat, kind, enc));
                self.cursor = 0;
            }
        }
    }

    /// Hand the finished fight back to the run.
    fn finish_fight(&mut self) {
        if let Some(ui) = self.combat.take() {
            if ui.is_over() {
                self.run.finish_combat(&ui.combat, ui.kind);
                self.rewards_open = self.run.rewards.is_some();
            } else {
                self.combat = Some(ui);
            }
        }
        self.cursor = 0;
    }

    // ---- menus ----------------------------------------------------------

    pub fn entries(&self) -> Vec<Entry> {
        let run = &self.run;
        if self.picking.is_some() {
            let kind = self.pick_kind();
            let mut v: Vec<Entry> = run
                .deck
                .iter()
                .enumerate()
                .map(|(i, card)| {
                    let def = card.def();
                    let title = format!("{} {}  [{}]", icons::DECK, def.display_name(), def.cost);
                    let color = if def.upgraded {
                        theme::GOOD
                    } else {
                        theme::kind_color(def.kind)
                    };
                    if kind == Some(PickKind::Upgrade) {
                        // Show what the upgrade does: before, then after.
                        if !card.upgradable() {
                            let why = if card.upgraded {
                                "Already upgraded."
                            } else {
                                "Can't be improved."
                            };
                            return Entry::new(Choice::Pick(i), title, why).enabled(false);
                        }
                        let up = card.id.upgraded_def();
                        let detail = format!(
                            "{}  →  {}  [{}]",
                            def.description(),
                            up.description(),
                            up.cost
                        );
                        return Entry::new(Choice::Pick(i), title, detail).color(color);
                    }
                    if matches!(kind, Some(PickKind::Remove | PickKind::Transform))
                        && !card.removable()
                    {
                        return Entry::new(
                            Choice::Pick(i),
                            title,
                            "Eternal: it can't leave your deck.",
                        )
                        .enabled(false);
                    }
                    if self.picking == Some(Pick::Innate) && !card.can_be_made_innate() {
                        return Entry::new(Choice::Pick(i), title, "Already Innate, or only junk.")
                            .enabled(false);
                    }
                    Entry::new(Choice::Pick(i), title, def.description()).color(color)
                })
                .collect();
            // The Locket's pick can't be put off: no Back.
            if self.picking != Some(Pick::Innate) {
                v.push(Entry::new(
                    Choice::BackFromPick,
                    "Back",
                    "Choose something else.",
                ));
            }
            return v;
        }
        match self.screen() {
            Screen::Ancient => run
                .offers
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let (tag, color) = match b.tier() {
                        Tier::Gift => ("Gift", theme::GOOD),
                        Tier::Bargain => ("Bargain", theme::GOLD),
                    };
                    Entry::new(
                        Choice::Boon(i),
                        format!("[{tag}] {}", b.name()),
                        b.description(run),
                    )
                    .preview(Preview::of_gain(b.gain))
                    .color(color)
                })
                .collect(),
            Screen::Rewards => self.reward_entries(self.cards_open()),
            Screen::QuickPool => self.pool_entries(),
            Screen::QuickShop => self.quick_shop_entries(),
            Screen::Rest => {
                let heal = (run.max_hp * REST_HEAL_PERCENT / 100)
                    .max(1)
                    .min(run.max_hp - run.hp);
                let cursed = !run.can_rest_heal();
                vec![
                    Entry::new(
                        Choice::RestHeal,
                        format!("{} Rest", icons::HEAL),
                        if cursed {
                            "The Chalice of Rot forbids healing.".to_string()
                        } else {
                            format!("Heal {heal} HP ({} / {}).", run.hp, run.max_hp)
                        },
                    )
                    .color(theme::GOOD)
                    .enabled(!cursed),
                    Entry::new(
                        Choice::RestUpgrade,
                        format!("{} Upgrade a card", icons::UPGRADE),
                        if run.has_upgradable_card() {
                            "Improve a card in your deck for the rest of the run."
                        } else {
                            "Every card in your deck is already upgraded."
                        },
                    )
                    .color(theme::KEYWORD)
                    .enabled(run.has_upgradable_card()),
                    Entry::new(Choice::Leave, "Leave", "Move on without doing anything."),
                ]
            }
            Screen::Event => {
                let mut v = Vec::new();
                if run.event().is_some_and(|e| e.result.is_some()) {
                    if run.rewards.is_some() {
                        v.push(
                            Entry::new(
                                Choice::ReviewRewards,
                                "Choose a card",
                                "Anything left behind is lost when you move on.",
                            )
                            .color(theme::GOLD),
                        );
                    }
                    v.push(Entry::new(Choice::Leave, "Continue", "Back to the map."));
                } else {
                    for (i, (o, ok)) in run.event_options().into_iter().enumerate() {
                        let mut entry =
                            Entry::new(Choice::EventOption(i), o.label, o.description(run))
                                .previews(
                                    o.gains.iter().map(|g| Preview::of_event_gain(*g)).collect(),
                                );
                        if !o.is_leaving() {
                            entry = entry.color(theme::SELECT);
                        }
                        v.push(entry.enabled(ok));
                    }
                }
                v
            }
            Screen::Shop => {
                let mut v = Vec::new();
                if let Some(Room::Shop(shop)) = &run.room {
                    for (i, it) in shop.cards.iter().enumerate() {
                        let def = it.item.def();
                        let title = if it.sold {
                            format!("SOLD  {}", def.display_name())
                        } else {
                            format!("{}  [{}]", def.display_name(), def.cost)
                        };
                        v.push(
                            Entry::new(Choice::BuyCard(i), title, def.description())
                                .preview(Some(Preview::Card(it.item)))
                                .color(theme::kind_color(def.kind))
                                .price(it.price)
                                .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    for (i, it) in shop.relics.iter().enumerate() {
                        let title = if it.sold {
                            format!("SOLD  {}", it.item.name())
                        } else {
                            format!("{} {}", icons::RELIC, it.item.name())
                        };
                        v.push(
                            Entry::new(Choice::BuyRelic(i), title, it.item.description())
                                .preview(Some(Preview::Relic(it.item)))
                                .color(theme::ACCENT)
                                .price(it.price)
                                .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    for (i, it) in shop.incense.iter().enumerate() {
                        let title = if it.sold {
                            format!("SOLD  {}", it.item.name())
                        } else {
                            format!("{} {}", it.item.icon(), it.item.name())
                        };
                        v.push(
                            Entry::new(Choice::BuyIncense(i), title, it.item.description())
                                .color(theme::ACCENT)
                                .price(it.price)
                                .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    for (i, it) in shop.gray.iter().enumerate() {
                        let def = it.item.def();
                        let title = if it.sold {
                            format!("SOLD  {}", def.display_name())
                        } else {
                            format!("{}  [{}]", def.display_name(), def.cost)
                        };
                        v.push(
                            Entry::new(Choice::BuyGray(i), title, def.description())
                                .preview(Some(Preview::Card(it.item)))
                                .color(theme::kind_color(def.kind))
                                .price(it.price)
                                .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    v.push(
                        Entry::new(
                            Choice::ShopRemoval,
                            format!("{} Remove a card", icons::REMOVE),
                            "Pay to remove a card from your deck.",
                        )
                        .price(shop.removal_price)
                        .enabled(!shop.removal_used && run.gold >= shop.removal_price),
                    );
                }
                v.push(Entry::new(
                    Choice::Register,
                    "Register",
                    "Gold spent at shops this run.",
                ));
                v.push(Entry::new(Choice::Leave, "Leave", "Leave the shop."));
                v
            }
            Screen::ActComplete => {
                let mut v = Vec::new();
                if run.rewards.is_some() {
                    v.push(
                        Entry::new(
                            Choice::ReviewRewards,
                            "Collect your rewards",
                            "Anything left behind is lost when you move on.",
                        )
                        .color(theme::GOLD),
                    );
                }
                v.push(Entry::new(
                    Choice::NextAct,
                    "Onward",
                    "Descend to the next act.",
                ));
                v
            }
            Screen::Victory => {
                let mut v = Vec::new();
                if run.rewards.is_some() {
                    v.push(
                        Entry::new(
                            Choice::ReviewRewards,
                            "Collect your rewards",
                            "Take what the last boss left behind before you finish.",
                        )
                        .color(theme::GOLD),
                    );
                }
                v.push(
                    Entry::new(
                        Choice::FinishRun,
                        "Finish the run",
                        "Keep this score and return to the main menu.",
                    )
                    .color(theme::GOOD),
                );
                v
            }
            Screen::GameOver => vec![
                Entry::new(
                    Choice::BackToMenu,
                    "Main menu",
                    "Start another run, or browse the library.",
                ),
                Entry::new(Choice::Quit, "Quit", "Leave the game."),
            ],
            Screen::Title => {
                let mut v = Vec::new();
                if let Some(saved) = &self.resume {
                    let r = &saved.run;
                    v.push(
                        Entry::new(
                            Choice::Continue,
                            "Continue run",
                            format!(
                                "Act {}, {}/{} HP, {}{} played. Seed {}.",
                                r.act,
                                r.hp,
                                r.max_hp,
                                // Gold is not used in Quick Play.
                                if r.mode == RunMode::Quick {
                                    String::new()
                                } else {
                                    format!("{} gold, ", r.gold)
                                },
                                gloam_core::score::format_time(saved.run_ms / 1000),
                                r.seed
                            ),
                        )
                        .color(theme::GOOD),
                    );
                }
                let (start, start_detail) = if self.resume.is_some() {
                    ("Start new run", "Asks first: it replaces the saved run.")
                } else {
                    ("Start run", "Choose who to play, then begin.")
                };
                v.push(Entry::new(Choice::StartRun, start, start_detail).color(theme::GOOD));
                v.push(
                    Entry::new(
                        Choice::QuickPlay,
                        "Quick Play",
                        "A short run: pick your cards, then three short acts with a free shop each.",
                    )
                    .color(theme::GOOD),
                );
                v.extend([
                    Entry::new(
                        Choice::OpenLibrary,
                        "Library",
                        "Every card, relic and enemy in the game.",
                    ),
                    Entry::new(
                        Choice::OpenHistory,
                        "Run history",
                        "Every finished run: scroll through them, sort and filter.",
                    ),
                    Entry::new(
                        Choice::OpenSettings,
                        "Settings",
                        "How much things move, and how long explanations take to appear.",
                    ),
                    Entry::new(Choice::Quit, "Quit", "Leave the game."),
                ]);
                v
            }
            Screen::NewRun | Screen::Library | Screen::History | Screen::Combat | Screen::Map => {
                Vec::new()
            }
        }
    }

    /// Quick Play's card pool: every card (selected ones marked), then Confirm.
    fn pool_entries(&self) -> Vec<Entry> {
        let full = self.quick_selected.len() >= POOL_PICKS;
        let mut v: Vec<Entry> = self
            .run
            .quick_pool
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let card = CardRef::from(*id);
                let def = card.def();
                let on = self.quick_selected.contains(&i);
                let title = format!(
                    "[{}] {}  [{}]",
                    if on { 'x' } else { ' ' },
                    def.display_name(),
                    def.cost
                );
                let color = if on {
                    theme::GOOD
                } else {
                    theme::kind_color(def.kind)
                };
                Entry::new(Choice::PoolToggle(i), title, def.description())
                    .preview(Some(Preview::Card(card)))
                    .color(color)
                    .enabled(on || !full)
            })
            .collect();
        let n = self.quick_selected.len();
        v.push(
            Entry::new(
                Choice::PoolConfirm,
                format!("Confirm ({n}/{POOL_PICKS})"),
                match n {
                    0 => "Take no cards and set out.".to_string(),
                    1 => "Add the selected card to your deck and set out.".to_string(),
                    _ => format!("Add the {n} selected cards to your deck and set out."),
                },
            )
            .color(theme::SELECT),
        );
        v
    }

    /// Quick Play's free shop: what each offer gives (taken ones marked), then Leave.
    fn quick_shop_entries(&self) -> Vec<Entry> {
        let mut v = Vec::new();
        if let Some(Room::QuickShop(shop)) = &self.run.room {
            for (i, o) in shop.offers.iter().enumerate() {
                let name = o.kind.name();
                let title = if o.taken {
                    format!("TAKEN  {name}")
                } else {
                    name.to_string()
                };
                let card_names = || {
                    o.cards
                        .iter()
                        .map(|c| c.def().display_name())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let detail = match o.kind {
                    OfferKind::Relic => match o.relic {
                        Some(r) => format!("{}: {}", r.name(), r.description()),
                        None => "A relic.".to_string(),
                    },
                    OfferKind::RareCards => format!("Pick 1 of 3 rare cards: {}.", card_names()),
                    OfferKind::TwoCards => {
                        format!("Two uncommon cards, both added: {}.", card_names())
                    }
                    OfferKind::RandomUpgrade => {
                        "One random card of your deck is upgraded.".to_string()
                    }
                    OfferKind::PickUpgrade => "Choose a card of your deck to upgrade.".to_string(),
                    OfferKind::Removal => "Choose a card to remove from your deck.".to_string(),
                    OfferKind::Incense => match o.incense {
                        Some(id) => format!("{}: {}", id.name(), id.description()),
                        None => "An incense.".to_string(),
                    },
                    OfferKind::Heal => {
                        format!("Heal to full ({} / {}).", self.run.hp, self.run.max_hp)
                    }
                    OfferKind::Vitality => format!(
                        "+{VITALITY} max HP and heal {VITALITY} ({} / {}).",
                        self.run.hp, self.run.max_hp
                    ),
                };
                let mut entry = Entry::new(Choice::TakeOffer(i), title, detail)
                    .color(if o.taken { theme::DIM } else { theme::ACCENT })
                    .enabled(!o.taken);
                if !o.taken && shop.taken >= SHOP_PICKS {
                    entry = entry.disabled_because("you already took 3 offers");
                }
                if let Some(r) = o.relic {
                    entry = entry.preview(Some(Preview::Relic(r)));
                } else if !o.cards.is_empty() {
                    entry = entry.previews(o.cards.iter().map(|c| Preview::Card(*c)).collect());
                }
                v.push(entry);
            }
        }
        v.push(Entry::new(Choice::Leave, "Leave", "Leave the shop."));
        v
    }

    /// Walk away from the spoils. In Quick Play's shop the rare-card choice is an
    /// offer that is spent once opened, so what is left of it is gone.
    fn leave_rewards(&mut self) {
        self.rewards_open = false;
        self.reward_cards_open = false;
        if matches!(self.run.room, Some(Room::QuickShop(_))) {
            self.run.rewards = None;
        }
    }

    /// Shut the card picker and put the cursor back on the way into it.
    fn close_card_picker(&mut self) {
        self.reward_cards_open = false;
        self.cursor = self
            .entries()
            .iter()
            .position(|e| e.choice == Choice::RewardCards)
            .unwrap_or(0);
    }

    /// The card picker over the spoils is open (and there are cards to pick from).
    pub fn cards_open(&self) -> bool {
        self.reward_cards_open && self.run.rewards.as_ref().is_some_and(|r| r.cards.is_some())
    }

    /// The spoils: the gold, a way to choose a card, the relic, and always last the way
    /// out. With the picker open it is the cards on offer and a way back instead.
    pub fn reward_entries(&self, picking_a_card: bool) -> Vec<Entry> {
        let run = &self.run;
        let mut v = Vec::new();
        if let Some(rw) = &run.rewards {
            if picking_a_card {
                for (i, id) in rw.cards.iter().flatten().enumerate() {
                    let def = id.def();
                    v.push(
                        Entry::new(
                            Choice::RewardCard(i),
                            format!("{}  [{}]", def.display_name(), def.cost),
                            def.description(),
                        )
                        .color(theme::kind_color(def.kind)),
                    );
                }
                v.push(Entry::new(
                    Choice::CloseCards,
                    "Back",
                    "Close this without taking a card.",
                ));
                return v;
            }
            if let Some(g) = rw.gold {
                v.push(
                    Entry::new(
                        Choice::Gold,
                        format!("{} {g} gold", icons::GOLD),
                        "Take the gold.",
                    )
                    .color(theme::GOLD),
                );
            }
            if let Some(cards) = &rw.cards {
                let more = if rw.extra_cards.is_some() {
                    " Another choice follows."
                } else {
                    ""
                };
                v.push(
                    Entry::new(
                        Choice::RewardCards,
                        format!("{} Add a card to your deck", icons::DECK),
                        format!("Choose one of {} cards, or none.{more}", cards.len()),
                    )
                    .color(theme::TEXT),
                );
                let instead = run.gold_for_skipping_cards();
                if instead > 0 {
                    v.push(
                        Entry::new(
                            Choice::RewardGoldInstead,
                            format!("{} {instead} gold instead of a card", icons::GOLD),
                            "Take the gold and leave the cards.",
                        )
                        .color(theme::GOLD),
                    );
                }
            }
            if let Some(id) = rw.incense {
                let full = if run.incense_has_room() {
                    ""
                } else {
                    " Your incense is full: discard one first."
                };
                v.push(
                    Entry::new(
                        Choice::RewardIncense,
                        format!("{} {}", id.icon(), id.name()),
                        format!("{}{full}", id.description()),
                    )
                    .color(theme::INCENSE)
                    .icon_color(theme::incense_color(id)),
                );
            }
            if let Some(r) = rw.relic {
                v.push(
                    Entry::new(
                        Choice::RewardRelic,
                        format!("{} Relic: {}", icons::relic(r), r.name()),
                        r.description(),
                    )
                    .preview(Some(Preview::Relic(r)))
                    .color(theme::ACCENT),
                );
            }
        }
        v.push(Entry::new(
            Choice::Proceed,
            if run.act_complete {
                "Continue"
            } else {
                "Continue to the map"
            },
            if run.act_complete {
                "Review unclaimed rewards before leaving this act."
            } else {
                "Leave the rest for now. You can come back for it until you enter the next room."
            },
        ));
        v
    }

    /// Show a claimed reward heading for the deck, the gold or the relics.
    fn animate_claim(
        &mut self,
        choice: Choice,
        card: Option<CardRef>,
        gold: Option<i32>,
        spot: Option<Rect>,
    ) {
        if !self.anim.enabled() {
            return;
        }
        match choice {
            Choice::RewardCard(_) => {
                if let (Some(card), Some(rect)) = (card, spot) {
                    self.anim.fly_to_deck(card, rect);
                }
            }
            Choice::Gold | Choice::RewardGoldInstead => {
                if let Some(g) = gold {
                    self.anim
                        .float_at(format!("+{g} gold"), theme::GOLD, Anchor::Gold);
                }
            }
            Choice::RewardRelic => {
                self.anim
                    .float_at("New relic", theme::ACCENT, Anchor::Relics);
            }
            Choice::RewardIncense => {
                self.anim
                    .float_at("New incense", theme::ACCENT, Anchor::Relics);
            }
            _ => {}
        }
    }

    fn activate(&mut self, choice: Choice) {
        // The ancient plants their staff before an offer is taken. Any key skips it.
        if matches!(choice, Choice::Boon(_))
            && self.anim.enabled()
            && self.flourish.is_none()
            && self.screen() == Screen::Ancient
        {
            self.flourish = Some((choice, self.clock));
            return;
        }
        self.activate_now(choice);
    }

    fn activate_now(&mut self, choice: Choice) {
        // Where the card being claimed is on screen, before it disappears.
        let claimed_spot = if self.anim.enabled() && matches!(choice, Choice::RewardCard(_)) {
            self.entries()
                .iter()
                .position(|e| e.choice == choice)
                .and_then(|idx| self.hits.iter().find(|h| h.hit == Hit::Choice(idx)))
                .map(|h| h.rect)
        } else {
            None
        };
        let (claimed_card, claimed_gold) = match (choice, &self.run.rewards) {
            (Choice::RewardCard(i), Some(rw)) => {
                (rw.cards.as_ref().and_then(|c| c.get(i)).copied(), None)
            }
            (Choice::Gold, Some(rw)) => (None, rw.gold),
            (Choice::RewardGoldInstead, Some(_)) => {
                (None, Some(self.run.gold_for_skipping_cards()))
            }
            _ => (None, None),
        };
        let result: Result<(), RunError> = match choice {
            Choice::Boon(i) => {
                let r = self.run.choose_boon(i);
                // A card choice arrives as rewards.
                self.rewards_open = self.run.rewards.is_some();
                r
            }
            Choice::Gold => self.run.claim_gold(),
            Choice::RewardGoldInstead => self.run.claim_gold_instead_of_card(),
            Choice::RewardCards => {
                self.reward_cards_open = true;
                self.cursor = 0;
                Ok(())
            }
            Choice::CloseCards => {
                self.close_card_picker();
                Ok(())
            }
            Choice::RewardCard(i) => {
                self.reward_cards_open = false;
                self.run.claim_card(i)
            }
            Choice::RewardIncense => self.run.claim_incense(),
            Choice::RewardRelic => self.run.claim_relic(),
            Choice::Proceed => {
                self.leave_rewards();
                Ok(())
            }
            Choice::ReviewRewards => {
                self.rewards_open = self.run.rewards.is_some();
                self.reward_cards_open = false;
                Ok(())
            }
            Choice::RestHeal => self.run.rest_heal().map(|_| ()),
            Choice::RestUpgrade => {
                self.picking = Some(Pick::RestUpgrade);
                Ok(())
            }
            Choice::ShopRemoval => {
                self.picking = Some(Pick::ShopRemoval);
                Ok(())
            }
            Choice::EventOption(i) => {
                let needs_card = self
                    .run
                    .event_options()
                    .get(i)
                    .is_some_and(|(o, ok)| *ok && o.pick().is_some());
                if needs_card {
                    self.picking = Some(Pick::Event(i));
                    Ok(())
                } else {
                    let r = self.run.event_choose(i);
                    // A choice of gray cards opens as the usual card reward screen.
                    self.rewards_open = r.is_ok() && self.run.rewards.is_some();
                    self.reward_cards_open = false;
                    r
                }
            }
            Choice::PoolToggle(i) => {
                if let Some(at) = self.quick_selected.iter().position(|&s| s == i) {
                    self.quick_selected.remove(at);
                } else if self.quick_selected.len() < POOL_PICKS {
                    self.quick_selected.push(i);
                }
                Ok(())
            }
            Choice::PoolConfirm => {
                let picks = self.quick_selected.clone();
                let r = self.run.confirm_pool(&picks);
                if r.is_ok() {
                    self.quick_selected.clear();
                }
                r
            }
            Choice::TakeOffer(i) => {
                let needs_card = match &self.run.room {
                    Some(Room::QuickShop(shop)) => {
                        shop.offers
                            .get(i)
                            .is_some_and(|o| o.kind.needs_deck_card() && !o.taken)
                            && shop.taken < SHOP_PICKS
                    }
                    _ => false,
                };
                if needs_card {
                    self.picking = Some(Pick::QuickOffer(i));
                    Ok(())
                } else {
                    let rare = matches!(
                        &self.run.room,
                        Some(Room::QuickShop(shop))
                            if shop.offers.get(i).is_some_and(|o| o.kind == OfferKind::RareCards)
                    );
                    let r = self.run.take_offer(i, None);
                    // Only the rare-card choice just taken arrives as rewards.
                    if rare && r.is_ok() {
                        self.rewards_open = self.run.rewards.is_some();
                    }
                    r
                }
            }
            Choice::Pick(i) => {
                self.pick_preview = None;
                let pick = self.picking.take();
                match pick {
                    Some(Pick::QuickOffer(offer)) => self.run.take_offer(offer, Some(i)),
                    Some(Pick::RestUpgrade) => self.run.rest_upgrade(i).map(|_| ()),
                    Some(Pick::ShopRemoval) => self.run.buy_removal(i).map(|_| ()),
                    Some(Pick::Event(option)) => self.run.event_pick(option, i),
                    Some(Pick::Innate) => self.run.choose_innate(i),
                    None => Ok(()),
                }
            }
            Choice::BackFromPick if self.picking == Some(Pick::Innate) => {
                self.notice = Some(run_error_text(RunError::InnatePending).to_string());
                Ok(())
            }
            Choice::BackFromPick => {
                self.picking = None;
                self.pick_preview = None;
                Ok(())
            }
            Choice::BuyCard(i) => self.run.buy_card(i),
            Choice::BuyRelic(i) => self.run.buy_relic(i),
            Choice::BuyIncense(i) => self.run.buy_incense(i),
            Choice::BuyGray(i) => self.run.buy_gray(i),
            Choice::Leave if self.run.event().is_some() => self.run.leave_event(),
            Choice::Leave => self.run.leave_room(),
            Choice::Register => Ok(()),
            Choice::NextAct => {
                let r = self.run.next_act();
                self.rewards_open = false;
                r
            }
            Choice::Quit => {
                self.quit = true;
                Ok(())
            }
            Choice::StartRun | Choice::QuickPlay => {
                self.menu.quick = choice == Choice::QuickPlay;
                // A saved run would be lost: make sure.
                if self.resume.is_some() {
                    self.confirm_new = true;
                    self.confirm_sel = ConfirmSel::No;
                } else {
                    self.begin_new_run_dialog();
                }
                Ok(())
            }
            Choice::Continue => {
                self.continue_run();
                Ok(())
            }
            Choice::BackToMenu => {
                self.back_to_menu();
                Ok(())
            }
            Choice::FinishRun => {
                self.record_run();
                self.back_to_menu();
                Ok(())
            }
            Choice::OpenLibrary => {
                self.open_library();
                Ok(())
            }
            Choice::OpenHistory => {
                self.open_history();
                Ok(())
            }
            Choice::OpenSettings => {
                self.open_options();
                Ok(())
            }
        };
        if let Err(e) = result {
            self.notice = Some(run_error_text(e).to_string());
        } else {
            self.animate_claim(choice, claimed_card, claimed_gold, claimed_spot);
        }
        // Buying keeps you in the shop and keeps your place in the list; the
        // main menu keeps its highlight too.
        if !matches!(
            choice,
            Choice::BuyCard(_)
                | Choice::BuyRelic(_)
                | Choice::BuyIncense(_)
                | Choice::BuyGray(_)
                | Choice::OpenLibrary
                | Choice::OpenHistory
                | Choice::OpenSettings
                | Choice::StartRun
                | Choice::QuickPlay
                | Choice::PoolToggle(_)
                | Choice::TakeOffer(_)
        ) {
            self.cursor = 0;
        }
        self.sync();
    }

    // ---- main menu and library -------------------------------------------

    fn open_library(&mut self) {
        self.library = LibraryState {
            tab: LibTab::Cards,
            cursor: 0,
            scroll: 0,
            upgraded: false,
            cards: CardFilter::default(),
            relics: RelicFilter::default(),
            enemies: EnemyFilter::default(),
            incense: IncenseFilter::default(),
            effects: EffectFilter::default(),
            focus: LibFocus::List,
            filter_cursor: 0,
            art: false,
            picked: None,
            list_top: 0,
        };
        self.mode = Mode::Library;
    }

    fn close_library(&mut self) {
        self.mode = Mode::Menu;
    }

    // ---- run history ------------------------------------------------------

    fn open_history(&mut self) {
        self.history = HistoryState {
            rows: std::mem::take(&mut self.history.rows),
            ..HistoryState::default()
        };
        self.history_wanted = true;
        self.mode = Mode::History;
    }

    fn close_history(&mut self) {
        self.history.searching = false;
        self.mode = Mode::Menu;
    }

    /// Give the history the runs read from the database.
    pub fn set_history(&mut self, rows: Vec<RunSummary>) {
        self.history.rows = rows;
        self.history_wanted = false;
        self.history_move(0);
    }

    /// The runs the history shows: filtered and sorted.
    pub fn history_runs(&self) -> Vec<&RunSummary> {
        self.history.view.apply(&self.history.rows)
    }

    /// Move the history cursor by `delta` runs, keeping it on screen.
    fn history_move(&mut self, delta: i32) {
        let len = self.history_runs().len();
        let h = &mut self.history;
        if len == 0 {
            h.cursor = 0;
            h.scroll = 0;
            return;
        }
        h.cursor = (h.cursor as i32 + delta).clamp(0, len as i32 - 1) as usize;
        if h.cursor < h.scroll {
            h.scroll = h.cursor;
        } else if h.cursor >= h.scroll + HISTORY_ROWS {
            h.scroll = h.cursor + 1 - HISTORY_ROWS;
        }
    }

    /// Step the sort (0) or result (1) filter, or start typing a seed (2).
    fn history_chip(&mut self, which: usize) {
        if which >= 2 {
            self.history.searching = true;
            return;
        }
        self.history.view.cycle(which);
        self.history.cursor = 0;
        self.history.scroll = 0;
    }

    fn on_history_key(&mut self, key: KeyEvent) {
        if self.history.searching {
            match key.code {
                KeyCode::Char(c) if c.is_ascii_alphanumeric() || c == '-' => {
                    if self.history.view.search.len() < 9 {
                        self.history.view.search.push(c.to_ascii_uppercase());
                    }
                }
                KeyCode::Backspace => {
                    self.history.view.search.pop();
                }
                KeyCode::Enter => self.history.searching = false,
                KeyCode::Esc => {
                    self.history.view.search.clear();
                    self.history.searching = false;
                }
                _ => return,
            }
            self.history.cursor = 0;
            self.history.scroll = 0;
            return;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Backspace | KeyCode::Char('q') => self.close_history(),
            KeyCode::Char('s') => self.history_chip(0),
            KeyCode::Char('f') => self.history_chip(1),
            KeyCode::Char('/') => self.history_chip(2),
            KeyCode::Char('x') => {
                self.history.view.clear();
                self.history.cursor = 0;
                self.history.scroll = 0;
            }
            KeyCode::Up | KeyCode::Char('k') => self.history_move(-1),
            KeyCode::Down | KeyCode::Char('j') => self.history_move(1),
            KeyCode::PageUp => self.history_move(-(HISTORY_ROWS as i32)),
            KeyCode::PageDown => self.history_move(HISTORY_ROWS as i32),
            KeyCode::Home => self.history_move(-(self.history.cursor as i32)),
            KeyCode::End => self.history_move(self.history_runs().len() as i32),
            _ => {}
        }
    }

    fn on_history_mouse(&mut self, m: MouseEvent) {
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                if let Some(Hit::HistRow(i)) = self.hit_at(m.column, m.row) {
                    self.history.cursor = i;
                }
            }
            MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                Some(Hit::HistRow(i)) => self.history.cursor = i,
                Some(Hit::HistChip(i)) => self.history_chip(i),
                Some(Hit::LibBack) => self.close_history(),
                _ => self.history.searching = false,
            },
            MouseEventKind::Down(MouseButton::Right) => self.close_history(),
            MouseEventKind::ScrollUp => self.history_move(-3),
            MouseEventKind::ScrollDown => self.history_move(3),
            _ => {}
        }
    }

    /// Replace the seed field with a fresh random seed.
    pub fn randomize_seed(&mut self) {
        self.menu.seed = Seed::random();
        self.menu.editing = None;
    }

    fn commit_seed(&mut self) {
        let Some(text) = self.menu.editing.clone() else {
            return;
        };
        match text.parse::<Seed>() {
            Ok(seed) => {
                self.menu.seed = seed;
                self.menu.editing = None;
            }
            Err(e) => self.notice = Some(format!("Not a seed: {e}.")),
        }
    }

    /// Type into the seed field. `true` if it was being edited (and took the key).
    fn edit_seed_key(&mut self, key: KeyEvent) -> bool {
        let Some(text) = self.menu.editing.as_mut() else {
            return false;
        };
        match key.code {
            KeyCode::Char(c) if c.is_ascii_alphanumeric() || c == '-' => {
                let letters = text.chars().filter(|c| *c != '-').count();
                if c == '-' || letters < 8 {
                    text.push(c.to_ascii_uppercase());
                }
            }
            KeyCode::Backspace => {
                text.pop();
            }
            KeyCode::Enter => self.commit_seed(),
            KeyCode::Esc => self.menu.editing = None,
            _ => {}
        }
        true
    }

    /// Step the chosen character by `delta`, wrapping.
    fn step_character(&mut self, delta: i32) {
        let all = gloam_core::character::Character::ALL;
        let at = all
            .iter()
            .position(|c| *c == self.menu.character)
            .unwrap_or(0) as i32;
        self.menu.character = all[(at + delta).rem_euclid(all.len() as i32) as usize];
    }

    fn on_new_run_key(&mut self, key: KeyEvent) {
        if self.edit_seed_key(key) {
            return;
        }
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.step_character(-1),
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Tab => self.step_character(1),
            KeyCode::Enter | KeyCode::Char(' ') => self.start_run(),
            KeyCode::Char('r') => self.randomize_seed(),
            KeyCode::Char('e') => self.menu.editing = Some(String::new()),
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Backspace => self.mode = Mode::Menu,
            _ => {}
        }
    }

    fn on_new_run_mouse(&mut self, m: MouseEvent) {
        let hit = self.hit_at(m.column, m.row);
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {}
            MouseEventKind::Down(MouseButton::Left) => {
                self.notice = None;
                if self.menu.editing.is_some() {
                    self.commit_seed();
                    if self.menu.editing.is_some() {
                        return;
                    }
                }
                match hit {
                    Some(Hit::CharPick(i)) => {
                        if let Some(c) = gloam_core::character::Character::ALL.get(i) {
                            self.menu.character = *c;
                        }
                    }
                    Some(Hit::CharSeed) => self.menu.editing = Some(String::new()),
                    Some(Hit::CharBegin) => self.start_run(),
                    Some(Hit::CharBack) => self.mode = Mode::Menu,
                    _ => {}
                }
            }
            MouseEventKind::Down(MouseButton::Right) => self.mode = Mode::Menu,
            MouseEventKind::ScrollUp => self.step_character(-1),
            MouseEventKind::ScrollDown => self.step_character(1),
            _ => {}
        }
    }

    fn on_title_key(&mut self, key: KeyEvent) {
        if self.confirm_new {
            return self.on_confirm_new_key(key.code);
        }
        if self.options.is_some() {
            return self.on_options_key(key.code);
        }
        let len = self.entries().len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.move_cursor(-1, len),
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => self.move_cursor(1, len),
            KeyCode::Char(c) if c.is_ascii_digit() => {
                let n = if c == '0' {
                    9
                } else {
                    c as usize - '1' as usize
                };
                self.cursor = n.min(len.saturating_sub(1));
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.activate_cursor(),
            KeyCode::Char('q') => self.quit = true,
            _ => {}
        }
    }

    fn lib_columns(&self) -> usize {
        if self.library.tab == LibTab::Cards {
            LIB_CARD_COLS
        } else {
            1
        }
    }

    /// Move the library cursor by `delta` items, keeping it on screen.
    fn lib_move(&mut self, delta: i32) {
        let len = self.library_len();
        if len == 0 {
            self.library.cursor = 0;
            return;
        }
        let cursor = (self.library.cursor as i32 + delta).clamp(0, len as i32 - 1);
        self.library.cursor = cursor as usize;
        self.lib_scroll_to_cursor();
    }

    /// The library's cards, filtered and sorted.
    pub fn library_cards(&self) -> Vec<CardRef> {
        self.library.cards.apply(
            CardId::ALL
                .iter()
                .map(|&id| CardRef {
                    id,
                    upgraded: self.library.upgraded,
                    innate: false,
                })
                .collect(),
        )
    }

    /// The library's relics, filtered.
    pub fn library_relics(&self) -> Vec<RelicId> {
        self.library.relics.apply()
    }

    /// The library's enemies, filtered and sorted.
    pub fn library_enemies(&self) -> Vec<EnemyKind> {
        self.library.enemies.apply()
    }

    /// The library's incense, filtered.
    pub fn library_incense(&self) -> Vec<gloam_core::incense::IncenseId> {
        self.library.incense.apply()
    }

    /// The library's statuses and card words, filtered.
    pub fn library_effects(&self) -> Vec<crate::libview::EffectItem> {
        self.library.effects.apply()
    }

    /// How many things the open library tab lists.
    pub fn library_len(&self) -> usize {
        match self.library.tab {
            LibTab::Cards => self.library_cards().len(),
            LibTab::Relics => self.library_relics().len(),
            LibTab::Enemies => self.library_enemies().len(),
            LibTab::Incense => self.library_incense().len(),
            LibTab::Effects => self.library_effects().len(),
            LibTab::Ancients | LibTab::Characters => self.library.tab.len(),
        }
    }

    /// The open tab's filter column, if it has one.
    pub fn lib_filters(&self) -> Option<&dyn Filters> {
        match self.library.tab {
            LibTab::Cards => Some(&self.library.cards),
            LibTab::Relics => Some(&self.library.relics),
            LibTab::Enemies => Some(&self.library.enemies),
            LibTab::Incense => Some(&self.library.incense),
            LibTab::Effects => Some(&self.library.effects),
            LibTab::Ancients | LibTab::Characters => None,
        }
    }

    fn lib_filters_mut(&mut self) -> Option<&mut dyn Filters> {
        match self.library.tab {
            LibTab::Cards => Some(&mut self.library.cards),
            LibTab::Relics => Some(&mut self.library.relics),
            LibTab::Enemies => Some(&mut self.library.enemies),
            LibTab::Incense => Some(&mut self.library.incense),
            LibTab::Effects => Some(&mut self.library.effects),
            LibTab::Ancients | LibTab::Characters => None,
        }
    }

    /// The pressable items of the open tab's filter column, as (group, item).
    pub fn lib_filter_items(&self) -> Vec<(usize, usize)> {
        self.lib_filters()
            .map_or_else(Vec::new, |f| libview::items(&f.groups()))
    }

    /// Press the filter item at `index` (a box steps, a radio button is chosen). The list
    /// starts again from its first entry.
    fn lib_press_filter(&mut self, index: usize) {
        let Some(&(g, i)) = self.lib_filter_items().get(index) else {
            return;
        };
        if let Some(f) = self.lib_filters_mut() {
            f.press(g, i);
        }
        self.library.filter_cursor = index;
        self.library.cursor = 0;
        self.library.scroll = 0;
        self.library.list_top = 0;
    }

    /// Put every filter box of the open tab back to off.
    fn lib_clear_filters(&mut self) {
        if let Some(f) = self.lib_filters_mut() {
            f.clear();
        }
        self.library.cursor = 0;
        self.library.scroll = 0;
        self.library.list_top = 0;
    }

    /// Step the sort (0), type filter (1) or rarity filter (2) of the deck viewer.
    fn cycle_view(&mut self, which: usize) {
        if self.overlay == Some(Overlay::Deck) {
            self.deck_view.cycle(which);
            self.overlay_cursor = 0;
        }
    }

    /// Move the highlight in the filter column.
    fn lib_filter_move(&mut self, delta: i32) {
        let n = self.lib_filter_items().len();
        if n > 0 {
            self.library.filter_cursor =
                (self.library.filter_cursor as i32 + delta).clamp(0, n as i32 - 1) as usize;
        }
    }

    /// Give the keys to the filter column (when the tab has one) or back to the list.
    fn lib_focus(&mut self, focus: LibFocus) {
        if focus == LibFocus::Filters && self.lib_filters().is_none() {
            return;
        }
        self.library.focus = focus;
        let n = self.lib_filter_items().len();
        self.library.filter_cursor = self.library.filter_cursor.min(n.saturating_sub(1));
    }

    fn lib_scroll_to_cursor(&mut self) {
        let row = self.library.cursor / self.lib_columns();
        if row < self.library.scroll {
            self.library.scroll = row;
        } else if row >= self.library.scroll + LIB_ROWS {
            self.library.scroll = row + 1 - LIB_ROWS;
        }
    }

    fn lib_set_tab(&mut self, tab: LibTab) {
        self.library = LibraryState {
            tab,
            cursor: 0,
            scroll: 0,
            focus: LibFocus::List,
            filter_cursor: 0,
            art: false,
            picked: None,
            list_top: 0,
            ..self.library
        };
    }

    fn lib_cycle_tab(&mut self, delta: i32) {
        let i = LibTab::ALL
            .iter()
            .position(|t| *t == self.library.tab)
            .unwrap_or(0) as i32;
        let n = LibTab::ALL.len() as i32;
        self.lib_set_tab(LibTab::ALL[(i + delta).rem_euclid(n) as usize]);
    }

    fn on_library_key(&mut self, key: KeyEvent) {
        let cols = self.lib_columns() as i32;
        let cards = self.library.tab == LibTab::Cards;
        // An ancient's whole picture: any of the usual ways out closes it.
        if self.library.art {
            if matches!(
                key.code,
                KeyCode::Esc | KeyCode::Enter | KeyCode::Backspace | KeyCode::Char('q' | ' ')
            ) {
                self.library.art = false;
                self.library.picked = None;
            }
            return;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Backspace | KeyCode::Char('q') => self.close_library(),
            KeyCode::Tab => self.lib_cycle_tab(1),
            KeyCode::BackTab => self.lib_cycle_tab(-1),
            KeyCode::Char('u') => {
                self.library.upgraded = !self.library.upgraded;
                self.library.cursor = self
                    .library
                    .cursor
                    .min(self.library_len().saturating_sub(1));
            }
            KeyCode::Char('1') => self.lib_set_tab(LibTab::Cards),
            KeyCode::Char('2') => self.lib_set_tab(LibTab::Relics),
            KeyCode::Char('3') => self.lib_set_tab(LibTab::Enemies),
            KeyCode::Char('4') => self.lib_set_tab(LibTab::Ancients),
            KeyCode::Char('5') => self.lib_set_tab(LibTab::Characters),
            KeyCode::Char('6') => self.lib_set_tab(LibTab::Incense),
            KeyCode::Char('7') => self.lib_set_tab(LibTab::Effects),
            KeyCode::Enter if self.library.tab == LibTab::Ancients => self.library.art = true,
            KeyCode::Char('c') => self.lib_clear_filters(),
            // `f` flips between the list and the filter column.
            KeyCode::Char('f') => self.lib_focus(match self.library.focus {
                LibFocus::List => LibFocus::Filters,
                LibFocus::Filters => LibFocus::List,
            }),
            _ if self.library.focus == LibFocus::Filters => self.on_library_filter_key(key),
            // Left from the first card column (or from any list with a filter column).
            KeyCode::Left | KeyCode::Char('h')
                if self.lib_filters().is_some()
                    && (!cards || self.library.cursor.is_multiple_of(self.lib_columns())) =>
            {
                self.lib_focus(LibFocus::Filters)
            }
            KeyCode::Left | KeyCode::Char('h') if cards => self.lib_move(-1),
            KeyCode::Right | KeyCode::Char('l') if cards => self.lib_move(1),
            KeyCode::Left | KeyCode::Char('h') => self.lib_cycle_tab(-1),
            KeyCode::Right | KeyCode::Char('l') => self.lib_cycle_tab(1),
            KeyCode::Up | KeyCode::Char('k') => self.lib_move(-cols),
            KeyCode::Down | KeyCode::Char('j') => self.lib_move(cols),
            KeyCode::Home => self.lib_move(-(self.library.cursor as i32)),
            KeyCode::End => self.lib_move(self.library_len() as i32),
            _ => {}
        }
    }

    /// Keys while the filter column has the focus: up and down move, space or Enter presses,
    /// right goes back to the list.
    fn on_library_filter_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.lib_filter_move(-1),
            KeyCode::Down | KeyCode::Char('j') => self.lib_filter_move(1),
            KeyCode::Home => self.lib_filter_move(i32::MIN / 2),
            KeyCode::End => self.lib_filter_move(i32::MAX / 2),
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.lib_press_filter(self.library.filter_cursor)
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Left | KeyCode::Char('h') => {
                self.lib_focus(LibFocus::List)
            }
            _ => {}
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

    fn activate_cursor(&mut self) {
        let entries = self.entries();
        let Some(entry) = entries.get(self.cursor) else {
            return;
        };
        if !entry.enabled {
            self.notice = Some(if entry.price.is_some() {
                "You can't buy that.".to_string()
            } else {
                "You can't choose that.".to_string()
            });
            return;
        }
        if self.pick_kind() == Some(PickKind::Upgrade) {
            match entry.choice {
                // The first Enter shows the card and what it becomes; the
                // second one upgrades it.
                Choice::Pick(i) if self.pick_preview != Some(i) => {
                    self.pick_preview = Some(i);
                    return;
                }
                Choice::BackFromPick if let Some(i) = self.pick_preview.take() => {
                    self.cursor = i;
                    return;
                }
                _ => {}
            }
        }
        self.activate(entry.choice);
    }

    // ---- map ------------------------------------------------------------

    pub fn available_nodes(&self) -> Vec<NodeId> {
        self.run.available_nodes()
    }

    fn enter_cursor_node(&mut self) {
        let nodes = self.available_nodes();
        let Some(&id) = nodes.get(self.cursor) else {
            return;
        };
        match self.run.enter_node(id) {
            Ok(kind) => {
                // A chest is opened on the rewards screen at once.
                self.rewards_open =
                    kind == gloam_core::map::NodeKind::Treasure && self.run.rewards.is_some();
                self.cursor = 0;
                self.sync();
            }
            Err(e) => self.notice = Some(run_error_text(e).to_string()),
        }
    }

    fn move_cursor(&mut self, delta: i32, len: usize) {
        if len == 0 {
            self.cursor = 0;
            return;
        }
        self.cursor = (self.cursor as i32 + delta).clamp(0, len as i32 - 1) as usize;
    }

    // ---- input ----------------------------------------------------------

    pub fn handle_event(&mut self, event: &Event) {
        // Any key or click skips what is playing, so animations never make
        // you wait. Moving the mouse doesn't count.
        if matches!(
            event,
            Event::Key(KeyEvent {
                kind: KeyEventKind::Press,
                ..
            }) | Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(_),
                ..
            })
        ) {
            let in_intro = self.anim.in_intro();
            self.anim.finish_all();
            // The press that cuts the bog short only does that.
            if in_intro {
                return;
            }
            // The press that cuts the ancient short only does that.
            if self.flourish.is_some() {
                self.finish_flourish();
                return;
            }
        }
        match event {
            Event::Key(k) if k.kind == KeyEventKind::Press => self.on_key(*k),
            Event::Mouse(m) => self.on_mouse(*m),
            _ => {}
        }
        self.sync();
        self.record_if_ended();
        self.queue_save();
        self.update_tip(event);
        self.flush_anim();
    }

    fn on_key(&mut self, key: KeyEvent) {
        self.notice = None;
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            // Outside a run there is nothing to lose. A second Ctrl-C while
            // asking means yes.
            if self.mode != Mode::Run || self.confirm_quit {
                self.quit = true;
            } else {
                self.ask_to_quit();
            }
            return;
        }
        match self.mode {
            Mode::Menu => return self.on_title_key(key),
            Mode::NewRun => return self.on_new_run_key(key),
            Mode::Library => return self.on_library_key(key),
            Mode::History => return self.on_history_key(key),
            Mode::Run => {}
        }
        if self.confirm_quit {
            self.on_confirm_key(key.code);
            return;
        }
        if self.options.is_some() {
            self.on_options_key(key.code);
            return;
        }
        if self.incense_menu.is_some() {
            self.on_incense_key(key.code);
            return;
        }
        if self.overlay.is_some() {
            if key.code == KeyCode::Char('u') {
                self.show_upgrades = !self.show_upgrades;
                return;
            }
            if self.on_overlay_key(key.code) {
                return;
            }
            if matches!(
                key.code,
                KeyCode::Esc
                    | KeyCode::Enter
                    | KeyCode::Char('d')
                    | KeyCode::Char('p')
                    | KeyCode::Char('m')
                    | KeyCode::Char('c')
                    | KeyCode::Char(' ')
            ) {
                self.overlay = None;
            }
            return;
        }
        match key.code {
            KeyCode::Char('q') => {
                self.ask_to_quit();
                return;
            }
            // F1-F3: the incense slots.
            KeyCode::F(n @ 1..=3) => {
                self.open_incense_menu(n as usize - 1);
                return;
            }
            KeyCode::Char('o' | '?') => {
                self.open_options();
                return;
            }
            // d = your deck, p = this fight's piles. They are different things.
            KeyCode::Char('d') => {
                self.open_overlay(Overlay::Deck);
                return;
            }
            KeyCode::Char('p') if self.combat.is_some() => {
                self.open_overlay(Overlay::Piles);
                return;
            }
            KeyCode::Char('m') => {
                self.open_overlay(Overlay::Map);
                return;
            }
            // c = the combat log, scrolled back from the newest line.
            KeyCode::Char('c') if self.combat.is_some() => {
                self.open_overlay(Overlay::Log);
                return;
            }
            _ => {}
        }
        match self.screen() {
            Screen::Combat => self.on_combat_key(key.code),
            Screen::Map => self.on_map_key(key.code),
            _ => self.on_menu_key(key.code),
        }
    }

    fn open_overlay(&mut self, which: Overlay) {
        self.overlay = Some(which);
        self.show_upgrades = false;
        self.overlay_cursor = 0;
        self.overlay_tab = 0;
        self.log_scroll = 0;
    }

    /// How many distinct cards the viewer is showing right now.
    pub fn overlay_len(&self) -> usize {
        self.overlay_cards().len()
    }

    /// The cards the viewer lists: the deck as filtered and sorted, or a pile
    /// (always sorted by name, so a pile doesn't give away what comes next).
    pub fn overlay_cards(&self) -> Vec<CardRef> {
        self.overlay_items().into_iter().map(|(c, _)| c).collect()
    }

    /// [`App::overlay_cards`], each with what it costs now when that differs from
    /// the printed cost (cards in a fight's piles can have been cut).
    pub fn overlay_items(&self) -> Vec<(CardRef, Option<i32>)> {
        let mut items: Vec<(CardRef, Option<i32>)> = match self.overlay {
            Some(Overlay::Deck) => self
                .deck_view
                .apply(self.run.deck.clone())
                .into_iter()
                .map(|c| (c, None))
                .collect(),
            Some(Overlay::Piles) => {
                let mut v = self
                    .combat
                    .as_ref()
                    .map(|ui| ui.pile_costs(self.overlay_tab))
                    .unwrap_or_default();
                v.sort_by_key(|(c, _)| (c.id.def().name, c.upgraded));
                v
            }
            Some(Overlay::Map) | Some(Overlay::Log) | None => Vec::new(),
        };
        if self.show_upgrades {
            for (c, cost) in &mut items {
                c.upgraded = true;
                *cost = None;
            }
        }
        items
    }

    fn overlay_set_tab(&mut self, tab: usize) {
        if self.overlay == Some(Overlay::Piles) {
            self.overlay_tab = tab.min(2);
            self.overlay_cursor = 0;
        }
    }

    /// Move around the deck / piles viewer. True if the key was used.
    fn on_overlay_key(&mut self, code: KeyCode) -> bool {
        if self.overlay == Some(Overlay::Log) {
            return self.on_log_key(code);
        }
        let len = self.overlay_len() as i32;
        let cols = LIB_COLS as i32;
        let step = |me: &mut App, d: i32| {
            me.overlay_cursor = (me.overlay_cursor as i32 + d).clamp(0, (len - 1).max(0)) as usize;
        };
        match code {
            KeyCode::Left | KeyCode::Char('h') => step(self, -1),
            KeyCode::Right | KeyCode::Char('l') => step(self, 1),
            KeyCode::Up | KeyCode::Char('k') => step(self, -cols),
            KeyCode::Down | KeyCode::Char('j') => step(self, cols),
            KeyCode::Home => step(self, -len),
            KeyCode::End => step(self, len),
            KeyCode::Char('s') if self.overlay == Some(Overlay::Deck) => self.cycle_view(0),
            KeyCode::Char('f') if self.overlay == Some(Overlay::Deck) => self.cycle_view(1),
            KeyCode::Char('r') if self.overlay == Some(Overlay::Deck) => self.cycle_view(2),
            KeyCode::Tab if self.overlay == Some(Overlay::Piles) => {
                self.overlay_set_tab((self.overlay_tab + 1) % 3)
            }
            KeyCode::BackTab if self.overlay == Some(Overlay::Piles) => {
                self.overlay_set_tab((self.overlay_tab + 2) % 3)
            }
            KeyCode::Char(c @ '1'..='3') if self.overlay == Some(Overlay::Piles) => {
                self.overlay_set_tab(c as usize - '1' as usize)
            }
            _ => return false,
        }
        true
    }

    /// Scroll the combat log. True if the key was used. (The draw clamps the far end.)
    fn on_log_key(&mut self, code: KeyCode) -> bool {
        const PAGE: usize = 10;
        let s = self.log_scroll;
        self.log_scroll = match code {
            KeyCode::Up | KeyCode::Char('k') => s + 1,
            KeyCode::Down | KeyCode::Char('j') => s.saturating_sub(1),
            KeyCode::PageUp => s + PAGE,
            KeyCode::PageDown => s.saturating_sub(PAGE),
            KeyCode::Home => usize::MAX / 2,
            KeyCode::End => 0,
            _ => return false,
        };
        true
    }

    fn on_overlay_mouse(&mut self, m: MouseEvent) {
        if self.overlay == Some(Overlay::Log)
            && matches!(
                m.kind,
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
            )
        {
            self.log_scroll = if m.kind == MouseEventKind::ScrollUp {
                self.log_scroll + 3
            } else {
                self.log_scroll.saturating_sub(3)
            };
            return;
        }
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                if let Some(Hit::LibItem(i)) = self.hit_at(m.column, m.row) {
                    self.overlay_cursor = i;
                }
            }
            MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                Some(Hit::LibTab(i)) => self.overlay_set_tab(i),
                Some(Hit::View(i)) => self.cycle_view(i),
                Some(Hit::LibItem(i)) => self.overlay_cursor = i,
                // Anywhere else closes it.
                _ => self.overlay = None,
            },
            MouseEventKind::Down(MouseButton::Right) => self.overlay = None,
            MouseEventKind::ScrollUp => {
                self.overlay_cursor = self.overlay_cursor.saturating_sub(LIB_COLS)
            }
            MouseEventKind::ScrollDown => {
                let last = self.overlay_len().saturating_sub(1);
                self.overlay_cursor = (self.overlay_cursor + LIB_COLS).min(last);
            }
            _ => {}
        }
    }

    /// How many rows the options show: the main menu has no run to abandon.
    pub fn option_rows(&self) -> usize {
        if self.mode == Mode::Run {
            OPTION_ROWS
        } else {
            OPT_ABANDON
        }
    }

    fn on_options_mouse(&mut self, m: MouseEvent) {
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                if let Some(Hit::OptRow(i)) = self.hit_at(m.column, m.row) {
                    self.options = Some(i);
                }
            }
            MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                Some(Hit::OptRow(i)) => {
                    self.options = Some(i);
                    self.options_step(i, 1);
                }
                // The gear again, or anywhere outside, closes it.
                _ => self.options = None,
            },
            MouseEventKind::Down(MouseButton::Right) => self.options = None,
            _ => {}
        }
    }

    fn open_options(&mut self) {
        self.options = Some(0);
        self.overlay = None;
        self.hover = None;
    }

    /// Change the option on `row` by one step (rows that are actions run).
    fn options_step(&mut self, row: usize, delta: i32) {
        match row {
            OPT_ANIM => {
                let all = AnimSpeed::ALL;
                let at = all
                    .iter()
                    .position(|s| *s == self.anim.speed())
                    .unwrap_or(0) as i32;
                self.set_anim_speed(all[(at + delta).rem_euclid(3) as usize]);
            }
            OPT_TIPS => self.tip_delay = self.tip_delay.step(delta),
            OPT_ABANDON | OPT_QUIT => {
                self.options = None;
                self.ask_to_quit();
                self.confirm_sel = if row == OPT_QUIT {
                    ConfirmSel::Yes
                } else {
                    ConfirmSel::Menu
                };
            }
            _ => {}
        }
    }

    fn on_options_key(&mut self, code: KeyCode) {
        let sel = self.options.unwrap_or(0);
        match code {
            KeyCode::Esc | KeyCode::Char('o' | '?') => self.options = None,
            KeyCode::Char('q') if self.mode == Mode::Run => {
                self.options = None;
                self.ask_to_quit();
            }
            KeyCode::Up | KeyCode::Char('k') => self.options = Some(sel.saturating_sub(1)),
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                self.options = Some((sel + 1).min(self.option_rows() - 1))
            }
            KeyCode::Left | KeyCode::Char('h') => self.options_step(sel, -1),
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Enter | KeyCode::Char(' ') => {
                self.options_step(sel, 1)
            }
            _ => {}
        }
    }

    fn ask_to_quit(&mut self) {
        self.confirm_quit = true;
        self.confirm_sel = ConfirmSel::No;
        self.overlay = None;
    }

    fn confirm(&mut self, sel: ConfirmSel) {
        match sel {
            ConfirmSel::Yes => {
                if self.screen() == Screen::Victory {
                    self.record_run();
                }
                self.quit = true;
            }
            ConfirmSel::Menu => self.back_to_menu(),
            ConfirmSel::No => self.confirm_quit = false,
        }
    }

    fn on_confirm_key(&mut self, code: KeyCode) {
        use ConfirmSel::*;
        let order = [Yes, Menu, No];
        let at = order
            .iter()
            .position(|s| *s == self.confirm_sel)
            .unwrap_or(2);
        match code {
            KeyCode::Char('y') | KeyCode::Char('Y') => self.confirm(Yes),
            KeyCode::Char('m') | KeyCode::Char('M') => self.confirm(Menu),
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => self.confirm(No),
            KeyCode::Left | KeyCode::Char('h') => self.confirm_sel = order[at.saturating_sub(1)],
            KeyCode::Right | KeyCode::Char('l') => self.confirm_sel = order[(at + 1).min(2)],
            KeyCode::Tab => self.confirm_sel = order[(at + 1) % 3],
            KeyCode::Enter | KeyCode::Char(' ') => self.confirm(self.confirm_sel),
            _ => {}
        }
    }

    /// Keys while choosing a card from the deck: a grid, or (for an upgrade
    /// that was picked) the card beside what it becomes.
    fn on_pick_key(&mut self, code: KeyCode) {
        let len = self.entries().len();
        let back = len.saturating_sub(1);
        if let Some(i) = self.pick_preview {
            match code {
                KeyCode::Left | KeyCode::Char('h') => self.cursor = i,
                KeyCode::Right | KeyCode::Char('l') => self.cursor = back,
                KeyCode::Enter | KeyCode::Char(' ') => self.activate_cursor(),
                KeyCode::Esc => {
                    self.pick_preview = None;
                    self.cursor = i;
                }
                _ => {}
            }
            return;
        }
        let cols = LIB_COLS as i32;
        match code {
            KeyCode::Left | KeyCode::Char('h') => self.move_cursor(-1, len),
            KeyCode::Right | KeyCode::Char('l') => self.move_cursor(1, len),
            KeyCode::Up | KeyCode::Char('k') => self.move_cursor(-cols, len),
            KeyCode::Down | KeyCode::Char('j') => self.move_cursor(cols, len),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = back,
            KeyCode::Enter | KeyCode::Char(' ') => self.activate_cursor(),
            KeyCode::Esc if self.picking == Some(Pick::Innate) => {
                self.notice = Some(run_error_text(RunError::InnatePending).to_string());
            }
            KeyCode::Esc => {
                self.picking = None;
                self.cursor = 0;
            }
            _ => {}
        }
    }

    fn on_menu_key(&mut self, code: KeyCode) {
        if self.picking.is_some() {
            return self.on_pick_key(code);
        }
        let len = self.entries().len();
        if self.screen() == Screen::QuickPool {
            // The pool is a grid: the arrows step by card and by row.
            let cols = POOL_COLS as i32;
            match code {
                KeyCode::Left | KeyCode::Char('h') => return self.move_cursor(-1, len),
                KeyCode::Right | KeyCode::Char('l') => return self.move_cursor(1, len),
                KeyCode::Up | KeyCode::Char('k') => return self.move_cursor(-cols, len),
                KeyCode::Down | KeyCode::Char('j') => return self.move_cursor(cols, len),
                _ => {}
            }
        }
        match code {
            KeyCode::Up | KeyCode::Left | KeyCode::Char('k') | KeyCode::Char('h') => {
                self.move_cursor(-1, len)
            }
            KeyCode::Down | KeyCode::Right | KeyCode::Char('j') | KeyCode::Char('l') => {
                self.move_cursor(1, len)
            }
            KeyCode::Char(c) if c.is_ascii_digit() => {
                let n = if c == '0' {
                    9
                } else {
                    c as usize - '1' as usize
                };
                self.cursor = n.min(len.saturating_sub(1));
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.activate_cursor(),
            // Esc closes the card picker; on the spoils themselves it is the same as
            // continuing to the map.
            KeyCode::Esc if self.screen() == Screen::Rewards && self.cards_open() => {
                self.close_card_picker();
            }
            KeyCode::Esc if self.screen() == Screen::Rewards => {
                self.leave_rewards();
            }
            KeyCode::Char('r')
                if matches!(self.screen(), Screen::ActComplete | Screen::Victory) =>
            {
                self.rewards_open = self.run.rewards.is_some()
            }
            _ => {}
        }
    }

    fn on_map_key(&mut self, code: KeyCode) {
        let len = self.available_nodes().len();
        match code {
            KeyCode::Left | KeyCode::Up | KeyCode::Char('h') | KeyCode::Char('k') => {
                self.move_cursor(-1, len)
            }
            KeyCode::Right
            | KeyCode::Down
            | KeyCode::Char('l')
            | KeyCode::Char('j')
            | KeyCode::Tab => self.move_cursor(1, len),
            KeyCode::Char(c) if c.is_ascii_digit() => {
                let n = if c == '0' {
                    9
                } else {
                    c as usize - '1' as usize
                };
                self.cursor = n.min(len.saturating_sub(1));
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.enter_cursor_node(),
            // Go back for rewards you skipped, or into the room you left.
            KeyCode::Char('r') => {
                if self.run.rewards.is_some() {
                    self.rewards_open = true;
                } else {
                    self.return_to_room();
                }
            }
            _ => {}
        }
    }

    /// Walk back into the shop or rest site that was just left.
    fn return_to_room(&mut self) {
        if self.run.left_room.is_none() {
            return;
        }
        match self.run.return_to_room() {
            Ok(()) => self.cursor = 0,
            Err(e) => self.notice = Some(run_error_text(e).to_string()),
        }
    }

    fn on_combat_key(&mut self, code: KeyCode) {
        let Some(ui) = self.combat.as_mut() else {
            return;
        };
        if ui.is_over() {
            if matches!(code, KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Esc) {
                self.finish_fight();
            }
            return;
        }
        if ui.offered().is_some() {
            match code {
                KeyCode::Left | KeyCode::Char('h') => ui.move_offer(-1),
                KeyCode::Right | KeyCode::Char('l') => ui.move_offer(1),
                KeyCode::Char(c @ '1'..='3') => ui.choose(c as usize - '1' as usize),
                KeyCode::Enter | KeyCode::Char(' ') => ui.choose_selected(),
                _ => {}
            }
            return;
        }
        if ui.targeting.is_some() {
            match code {
                KeyCode::Left | KeyCode::Char('h') | KeyCode::Up | KeyCode::Char('k') => {
                    ui.move_target(-1)
                }
                KeyCode::Right
                | KeyCode::Char('l')
                | KeyCode::Down
                | KeyCode::Char('j')
                | KeyCode::Tab => ui.move_target(1),
                KeyCode::Enter | KeyCode::Char(' ') => ui.confirm_target(),
                KeyCode::Esc | KeyCode::Backspace => ui.cancel_targeting(),
                _ => {}
            }
            return;
        }
        match code {
            KeyCode::Left | KeyCode::Char('h') => ui.move_selection(-1),
            KeyCode::Right | KeyCode::Char('l') => ui.move_selection(1),
            KeyCode::Char(c) if c.is_ascii_digit() => {
                let n = if c == '0' {
                    9
                } else {
                    c as usize - '1' as usize
                };
                ui.select(n);
            }
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Up | KeyCode::Char('k') => {
                ui.play_selected()
            }
            KeyCode::Char('e') => ui.end_turn(),
            _ => {}
        }
    }

    fn hit_at(&self, x: u16, y: u16) -> Option<Hit> {
        self.hits
            .iter()
            .rev()
            .find(|h| crate::widgets::contains(h.rect, x, y))
            .map(|h| h.hit)
    }

    fn on_mouse(&mut self, m: MouseEvent) {
        match self.mode {
            Mode::Menu => return self.on_title_mouse(m),
            Mode::NewRun => return self.on_new_run_mouse(m),
            Mode::Library => return self.on_library_mouse(m),
            Mode::History => return self.on_history_mouse(m),
            Mode::Run => {}
        }
        // The room under the pointer, for the map to light up its way.
        self.map_hover = match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => match self.hit_at(m.column, m.row) {
                Some(Hit::MapNode(id)) => Some(id),
                Some(Hit::Node(i)) => self.run.available_nodes().get(i).copied(),
                _ => None,
            },
            _ => None,
        };
        if self.confirm_quit {
            match m.kind {
                MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                    match self.hit_at(m.column, m.row) {
                        Some(Hit::ConfirmYes) => self.confirm_sel = ConfirmSel::Yes,
                        Some(Hit::ConfirmMenu) => self.confirm_sel = ConfirmSel::Menu,
                        Some(Hit::ConfirmNo) => self.confirm_sel = ConfirmSel::No,
                        _ => {}
                    }
                }
                MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                    Some(Hit::ConfirmYes) => self.confirm(ConfirmSel::Yes),
                    Some(Hit::ConfirmMenu) => self.confirm(ConfirmSel::Menu),
                    // The No button, or anywhere outside the dialog.
                    _ => self.confirm(ConfirmSel::No),
                },
                MouseEventKind::Down(MouseButton::Right) => self.confirm_quit = false,
                _ => {}
            }
            return;
        }
        if self.options.is_some() {
            return self.on_options_mouse(m);
        }
        if self.incense_menu.is_some() {
            return self.on_incense_mouse(m);
        }
        if self.overlay.is_some() {
            return self.on_overlay_mouse(m);
        }
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => self.on_hover(m.column, m.row),
            MouseEventKind::Down(MouseButton::Left) => {
                self.notice = None;
                if self.overlay.is_some() {
                    self.overlay = None;
                    return;
                }
                self.on_click(m.column, m.row);
            }
            MouseEventKind::Down(MouseButton::Right) => {
                if self.overlay.is_some() {
                    self.overlay = None;
                } else if let Some(ui) = self.combat.as_mut() {
                    ui.cancel_targeting();
                } else if let Some(i) = self.pick_preview.take() {
                    self.cursor = i;
                } else if self.picking == Some(Pick::Innate) {
                    self.notice = Some(run_error_text(RunError::InnatePending).to_string());
                } else if self.picking.take().is_some() {
                    self.cursor = 0;
                }
            }
            MouseEventKind::ScrollUp => self.on_scroll(-1),
            MouseEventKind::ScrollDown => self.on_scroll(1),
            _ => {}
        }
    }

    fn on_title_mouse(&mut self, m: MouseEvent) {
        if self.confirm_new {
            return self.on_confirm_new_mouse(m);
        }
        if self.options.is_some() {
            return self.on_options_mouse(m);
        }
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                if let Some(Hit::Choice(i)) = self.hit_at(m.column, m.row) {
                    self.cursor = i;
                }
            }
            MouseEventKind::Down(MouseButton::Left) => {
                self.notice = None;
                if let Some(Hit::Choice(i)) = self.hit_at(m.column, m.row) {
                    self.cursor = i;
                    self.activate_cursor();
                }
            }
            MouseEventKind::ScrollUp => {
                let len = self.entries().len();
                self.move_cursor(-1, len);
            }
            MouseEventKind::ScrollDown => {
                let len = self.entries().len();
                self.move_cursor(1, len);
            }
            _ => {}
        }
    }

    /// Open the start-run dialog.
    fn begin_new_run_dialog(&mut self) {
        self.menu.editing = None;
        self.mode = Mode::NewRun;
    }

    fn answer_new_run(&mut self, yes: bool) {
        self.confirm_new = false;
        self.confirm_sel = ConfirmSel::No;
        if yes {
            self.begin_new_run_dialog();
        }
    }

    fn on_confirm_new_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('y') | KeyCode::Char('Y') => self.answer_new_run(true),
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc | KeyCode::Char('q') => {
                self.answer_new_run(false)
            }
            KeyCode::Left
            | KeyCode::Right
            | KeyCode::Tab
            | KeyCode::Char('h')
            | KeyCode::Char('l') => {
                self.confirm_sel = if self.confirm_sel == ConfirmSel::Yes {
                    ConfirmSel::No
                } else {
                    ConfirmSel::Yes
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.answer_new_run(self.confirm_sel == ConfirmSel::Yes)
            }
            _ => {}
        }
    }

    fn on_confirm_new_mouse(&mut self, m: MouseEvent) {
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => match self.hit_at(m.column, m.row) {
                Some(Hit::ConfirmYes) => self.confirm_sel = ConfirmSel::Yes,
                Some(Hit::ConfirmNo) => self.confirm_sel = ConfirmSel::No,
                _ => {}
            },
            MouseEventKind::Down(MouseButton::Left) => {
                let yes = self.hit_at(m.column, m.row) == Some(Hit::ConfirmYes);
                self.answer_new_run(yes);
            }
            MouseEventKind::Down(MouseButton::Right) => self.answer_new_run(false),
            _ => {}
        }
    }

    fn on_library_mouse(&mut self, m: MouseEvent) {
        // The ancient's whole picture goes away at a click.
        if self.library.art {
            if matches!(m.kind, MouseEventKind::Down(_)) {
                self.library.art = false;
                self.library.picked = None;
            }
            return;
        }
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => match self.hit_at(m.column, m.row) {
                // Pointing at things moves the highlight, never the keyboard focus.
                Some(Hit::LibItem(i)) => self.library.cursor = i,
                Some(Hit::LibFilter(i)) => self.library.filter_cursor = i,
                _ => {}
            },
            MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                Some(Hit::LibTab(i)) => self.lib_set_tab(LibTab::ALL[i.min(LibTab::ALL.len() - 1)]),
                // A second click on the same ancient opens their picture. Pointing at one
                // does not count as the first.
                Some(Hit::LibItem(i)) => {
                    self.library.art =
                        self.library.tab == LibTab::Ancients && self.library.picked == Some(i);
                    self.library.picked = Some(i);
                    self.library.cursor = i;
                    self.library.focus = LibFocus::List;
                }
                Some(Hit::LibArt) => self.library.art = true,
                Some(Hit::LibFilter(i)) => {
                    self.library.focus = LibFocus::Filters;
                    self.lib_press_filter(i);
                }
                Some(Hit::LibBack) => self.close_library(),
                _ => {}
            },
            MouseEventKind::Down(MouseButton::Right) => self.close_library(),
            // The wheel scrolls the card grid a row at a time.
            MouseEventKind::ScrollUp => self.lib_move(-(self.lib_columns() as i32)),
            MouseEventKind::ScrollDown => self.lib_move(self.lib_columns() as i32),
            _ => {}
        }
    }

    fn on_scroll(&mut self, delta: i32) {
        if self.overlay.is_some() {
            return;
        }
        match self.screen() {
            Screen::Combat => {
                if let Some(ui) = self.combat.as_mut() {
                    if ui.offered().is_some() {
                        ui.move_offer(delta);
                    } else if ui.targeting.is_some() {
                        ui.move_target(delta);
                    } else {
                        ui.move_selection(delta);
                    }
                }
            }
            Screen::Map => {
                let len = self.available_nodes().len();
                self.move_cursor(delta, len);
            }
            _ if self.picking.is_some() => {
                if self.pick_preview.is_none() {
                    let len = self.entries().len();
                    self.move_cursor(delta * LIB_COLS as i32, len);
                }
            }
            _ => {
                let len = self.entries().len();
                self.move_cursor(delta, len);
            }
        }
    }

    fn on_hover(&mut self, x: u16, y: u16) {
        if self.overlay.is_some() {
            return;
        }
        let hit = self.hit_at(x, y);
        // Off the cards nothing is pointed at, so the hand rests. (While aiming, the aimed
        // card stays up.)
        if !matches!(hit, Some(Hit::Card(_)))
            && let Some(ui) = self.combat.as_mut()
            && ui.targeting.is_none()
        {
            ui.focused = false;
        }
        match hit {
            Some(Hit::Card(i)) => {
                if let Some(ui) = self.combat.as_mut()
                    && ui.targeting.is_none()
                    && !ui.is_over()
                {
                    ui.select(i);
                }
            }
            Some(Hit::Enemy(i)) => {
                if let Some(ui) = self.combat.as_mut()
                    && let Some(t) = ui.targeting.as_mut()
                    && ui.combat.enemies.get(i).is_some_and(|e| e.is_alive())
                {
                    t.cursor = i;
                }
            }
            Some(Hit::Offer(i)) => {
                if let Some(ui) = self.combat.as_mut() {
                    ui.offer_cursor = i.min(2);
                }
            }
            Some(Hit::Choice(i)) | Some(Hit::Node(i)) | Some(Hit::PoolCard(i)) => self.cursor = i,
            Some(Hit::PoolConfirm) => self.cursor = self.run.quick_pool.len(),
            _ => {}
        }
    }

    fn on_click(&mut self, x: u16, y: u16) {
        let Some(hit) = self.hit_at(x, y) else {
            return;
        };
        match hit {
            Hit::Card(i) => {
                if let Some(ui) = self.combat.as_mut()
                    && !ui.is_over()
                {
                    ui.play(i);
                }
            }
            Hit::Enemy(i) => {
                if let Some(ui) = self.combat.as_mut() {
                    ui.click_enemy(i);
                }
            }
            Hit::Offer(i) => {
                if let Some(ui) = self.combat.as_mut() {
                    ui.choose(i);
                }
            }
            Hit::EndTurn => {
                if let Some(ui) = self.combat.as_mut()
                    && !ui.is_over()
                {
                    ui.end_turn();
                }
            }
            Hit::Anywhere => self.finish_fight(),
            Hit::Pile(kind) => {
                if self.combat.is_some() {
                    self.open_overlay(Overlay::Piles);
                    self.overlay_tab = match kind {
                        PileKind::Draw => 0,
                        PileKind::Discard => 1,
                        PileKind::Exhaust => 2,
                    };
                }
            }
            Hit::Energy | Hit::Message => {}
            Hit::Log => {
                if self.combat.is_some() {
                    self.open_overlay(Overlay::Log);
                }
            }
            Hit::Deck => self.open_overlay(Overlay::Deck),
            Hit::MapButton => self.open_overlay(Overlay::Map),
            Hit::Return => self.return_to_room(),
            Hit::Options => self.open_options(),
            Hit::Incense(i) => self.open_incense_menu(i),
            Hit::Relic(_)
            | Hit::OptRow(_)
            | Hit::IncenseRow(_)
            | Hit::Player
            | Hit::Mush
            | Hit::MapNode(_) => {}
            Hit::Rewards => {
                self.rewards_open = self.run.rewards.is_some();
                self.reward_cards_open = false;
            }
            Hit::ConfirmYes
            | Hit::ConfirmMenu
            | Hit::ConfirmNo
            | Hit::LibTab(_)
            | Hit::LibItem(_)
            | Hit::View(_)
            | Hit::LibFilter(_)
            | Hit::LibArt
            | Hit::HistRow(_)
            | Hit::HistChip(_)
            | Hit::CharPick(_)
            | Hit::CharSeed
            | Hit::CharBegin
            | Hit::CharBack
            | Hit::LibBack => {}
            Hit::Choice(i) => {
                self.cursor = i;
                self.activate_cursor();
            }
            Hit::PoolCard(i) => {
                if self.screen() == Screen::QuickPool {
                    self.cursor = i;
                    self.activate_cursor();
                }
            }
            Hit::PoolConfirm => {
                if self.screen() == Screen::QuickPool {
                    // Confirm is the entry after the cards.
                    self.cursor = self.run.quick_pool.len();
                    self.activate_cursor();
                }
            }
            Hit::Node(i) => {
                self.cursor = i;
                self.enter_cursor_node();
            }
        }
    }
}
