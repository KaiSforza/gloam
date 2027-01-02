//! Application state and input handling. Keyboard and mouse both end up as
//! the same few operations, so everything is reachable either way.

use crate::anim::{Anchor, Anchors, Anim, AnimSpeed, SchedCtx};
use crate::input::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use crate::theme;
use crate::upgrade::UpgradePop;
use gloam_core::card::CardRef;
use gloam_core::enemy::EnemyKind;
use gloam_core::incense::{IncenseId, SLOTS};
use gloam_core::map::NodeId;
use gloam_core::relic::RelicId;
use gloam_core::score::Score;
use gloam_core::seed::Seed;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::event::{ClaimKind, GameEvent, UpgradedCard};
use gloam_middle::history::is_seed_char;
use gloam_middle::save::RunSummary;
pub use gloam_middle::session::Overlay;
use gloam_middle::session::{IncenseAct, IncenseTry, Mode, PickCancel, Screen, Session};
use gloam_middle::text::{PileKind, claim_float};
use ratatui::layout::Rect;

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

/// The open incense menu: which slot, and which row is highlighted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IncenseMenu {
    pub slot: usize,
    pub sel: usize,
}

/// The rows of the options menu.
pub const OPTION_ROWS: usize = 7;
pub const OPT_ANIM: usize = 0;
pub const OPT_TIPS: usize = 1;
pub const OPT_CONFIRM: usize = 2;
pub const OPT_SCROLL: usize = 3;
pub const OPT_BAR: usize = 4;
pub const OPT_ABANDON: usize = 5;
pub const OPT_QUIT: usize = 6;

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
    /// The line that goes into the room a tap chose (Confirm choices).
    MapGo,
    /// The word "Relics" in the top bar: it opens the relics window.
    RelicsLabel,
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
    /// The Cancel button in the top bar: Esc, for a screen with no such key.
    Cancel,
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
    /// Leave the run saved and go back to the main menu.
    Menu,
    /// Keep playing. The default, so a stray Enter is safe.
    No,
}

pub const LIB_COLS: usize = 7;
pub const LIB_ROWS: usize = 2;
/// Columns of Quick Play's card pool grid.
pub const POOL_COLS: usize = 5;
/// Cards across in the library, which has a filter column beside them.
pub const LIB_CARD_COLS: usize = 5;
/// Lines PgUp and PgDn scroll a library entry's detail.
pub const LIB_SCROLL_STEP: i32 = 8;

pub use gloam_middle::session::{LibFocus, LibTab};

/// What the library screen keeps for itself: the rest of its state is the session's
/// `library`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LibraryUi {
    /// The selected ancient's whole picture is showing, full screen.
    pub art: bool,
    /// The entry a click last chose; a second click on it does more (opens the picture).
    /// Pointing alone never sets it.
    pub picked: Option<usize>,
    /// The first row a one-line list shows. It moves only when the highlight leaves the rows
    /// in view, so pointing at a row never scrolls the list under the pointer.
    pub list_top: usize,
    /// Which of the selected enemy's animations the enemies tab plays (0 is the first).
    pub enemy_anim: usize,
    /// The clock when that animation last started, so it plays from its first step.
    pub enemy_anim_t0: u64,
}

/// How many runs the history lists at once.
pub const HISTORY_ROWS: usize = 28;

#[derive(Clone, Copy, Debug)]
pub struct HitRegion {
    pub rect: Rect,
    pub hit: Hit,
}

pub struct App {
    /// The game: the run, the fight and what is being chosen.
    pub session: Session,
    /// Highlighted entry (menus) or available node (map).
    pub cursor: usize,
    /// The map room the pointer is over.
    pub map_hover: Option<usize>,
    /// With Confirm choices on: the room tapped once, and where you stood then. A second
    /// tap on it goes in; once you have moved on it counts for nothing.
    pub map_armed: Option<(Option<NodeId>, NodeId)>,
    /// The highlighted card of the deck / piles viewer (which one is open, and its
    /// sort, pile and scroll, are the session's `viewer`).
    pub overlay_cursor: usize,
    /// Asking whether to quit. Nothing else reacts while this is open.
    pub confirm_quit: bool,
    /// The menu over one incense slot: burn or throw it, or discard it.
    pub incense_menu: Option<IncenseMenu>,
    /// Which button of the quit dialog is highlighted (starts on No).
    pub confirm_sel: ConfirmSel,
    /// Regions registered by the last draw, for mouse input.
    pub hits: Vec<HitRegion>,
    pub lib_ui: LibraryUi,
    /// Animation state. Off unless switched on, so tests see final states.
    pub anim: Anim,
    /// Where things were on screen in the last frame.
    pub anchors: Anchors,
    /// The last finished frame, for wiping from it to the next screen.
    pub prev_frame: Option<ratatui::buffer::Buffer>,
    pub last_key: Option<(u8, Screen)>,
    /// An offer the ancient is taking (with the clock when it began): they plant
    /// their staff first, then it happens.
    pub flourish: Option<(Command, u64)>,
    /// Cards being shown upgraded, one at a time, over the screen. Modal.
    pub upgrade_pop: Option<UpgradePop>,
    /// The offer last looked at on the ancient's screen, and since when.
    pub glance: (usize, u64),
    /// Milliseconds since the app started, from `tick`.
    pub clock: u64,
    /// The card whose explanation is waiting to appear, or showing.
    pub tip: Option<TipState>,
    /// An enemy or relic the mouse is resting on, and since when.
    pub hover: Option<(HoverTarget, u64)>,
    /// What the keyboard is inspecting in a fight (`i`): its explanation shows at once, and
    /// keys do not play cards until Esc. View only: the session never hears of it.
    pub inspect: Option<HoverTarget>,
    /// How long explanations take to appear.
    pub tip_delay: TipDelay,
    /// The options menu, with its highlighted row, while it is open.
    pub options: Option<usize>,
    /// Set by the last draw: the terminal is smaller than the game needs, so input is ignored.
    pub(crate) too_small: bool,
    /// Draw with no colours (`NO_COLOR`): set once at startup by the terminal front end.
    pub no_color: bool,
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
        let mut session = Session::new(seed);
        session.ui.history_page = HISTORY_ROWS;
        App {
            session,
            cursor: 0,
            overlay_cursor: 0,
            confirm_quit: false,
            incense_menu: None,
            confirm_sel: ConfirmSel::No,
            hits: Vec::new(),
            lib_ui: LibraryUi::default(),
            map_hover: None,
            map_armed: None,
            anim: Anim::default(),
            anchors: Anchors::default(),
            prev_frame: None,
            last_key: None,
            flourish: None,
            upgrade_pop: None,
            glance: (0, 0),
            clock: 0,
            tip: None,
            hover: None,
            inspect: None,
            tip_delay: TipDelay::default(),
            options: None,
            too_small: false,
            no_color: false,
        }
    }

    // ---- card explanations -----------------------------------------------

    /// The card the keyboard (or the mouse, which moves the same selection)
    /// is on, if this screen has cards to explain.
    fn selected_card_index(&self) -> Option<usize> {
        match self.session.screen() {
            Screen::Combat => self
                .session
                .combat
                .as_ref()
                .filter(|ui| !ui.combat.hand.is_empty())
                .map(|ui| ui.selected),
            _ => self
                .session
                .entries()
                .get(self.cursor)
                .and_then(|e| e.explains_itself().then_some(self.cursor)),
        }
    }

    /// The card under the pointer, if any.
    fn card_under(&self, x: u16, y: u16) -> Option<usize> {
        match (self.hit_at(x, y)?, self.session.screen()) {
            (Hit::Card(i), Screen::Combat) => Some(i),
            (Hit::Choice(i), s) if s != Screen::Combat => self
                .session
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
            && self.inspect.is_none()
            && !self.menus_open()
    }

    /// Something modal is on top, so nothing underneath explains itself.
    fn menus_open(&self) -> bool {
        self.options.is_some()
            || self.confirm_quit
            || self.session.ui.viewer.open.is_some()
            || self.incense_menu.is_some()
    }

    // ---- incense --------------------------------------------------------

    /// The incense held now: in a fight, the fight's (what has been used there is gone
    /// even though the run hears of it only when the fight is over).
    pub fn incense_held(&self) -> [Option<IncenseId>; SLOTS] {
        self.session.incense_held()
    }

    /// The rows of the menu over the incense in `slot`: what it says, what it does, and
    /// whether it can be done now.
    pub fn incense_rows(&self, slot: usize) -> Vec<(IncenseAct, String, bool)> {
        self.session.incense_rows(slot)
    }

    /// Open the menu over an incense slot, if there is something in it.
    pub fn open_incense_menu(&mut self, slot: usize) {
        if self.session.incense_in(slot).is_none() {
            return;
        }
        self.combat_command(CombatCommand::CancelTargeting);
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
        // The session says whether the row is open and does it; the menu is done with
        // unless the row was shut.
        let hp = self.session.run.hp;
        if self.session.incense_row(m.slot, row) == IncenseTry::Done {
            self.incense_menu = None;
            // Burned outside a fight: say what it healed.
            let healed = self.session.run.hp - hp;
            if self.session.combat.is_none() && healed > 0 {
                self.anim
                    .float_at(format!("+{healed} HP"), theme::HP, Anchor::Center);
            }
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
            // The wheel moves the row, as Up and Down do.
            MouseEventKind::ScrollUp => self.move_incense_menu(-1),
            MouseEventKind::ScrollDown => self.move_incense_menu(1),
            _ => {}
        }
    }

    /// The enemy or relic that has been looked at long enough to explain.
    pub fn hover_ready(&self) -> Option<HoverTarget> {
        if let Some(target) = self.inspect {
            return (!self.menus_open()).then_some(target);
        }
        let (target, since) = self.hover?;
        (self.clock >= since + self.tip_delay.ms() && !self.menus_open()).then_some(target)
    }

    /// Whether the keyboard may inspect now: a fight that waits for a card, with no aim, no
    /// confirmation and no incense offer open.
    fn can_inspect(&self) -> bool {
        self.session.mode == Mode::Run
            && self.session.screen() == Screen::Combat
            && self.session.combat.as_ref().is_some_and(|ui| {
                ui.input_open()
                    && ui.offered().is_none()
                    && ui.targeting.is_none()
                    && ui.confirming.is_none()
            })
    }

    /// What `i` cycles through, in order: you, Mush, each living enemy, the relics, the
    /// incense.
    fn inspect_targets(&self) -> Vec<HoverTarget> {
        let Some(ui) = self.session.combat.as_ref() else {
            return Vec::new();
        };
        let mut out = vec![HoverTarget::Player];
        if ui.combat.mush().is_some() {
            out.push(HoverTarget::Mush);
        }
        out.extend(
            ui.combat
                .enemies
                .iter()
                .enumerate()
                .filter(|(_, e)| e.is_alive())
                .map(|(i, _)| HoverTarget::Enemy(i)),
        );
        out.extend((0..self.session.run.relics.len()).map(HoverTarget::Relic));
        out.extend(
            self.incense_held()
                .iter()
                .enumerate()
                .filter(|(_, held)| held.is_some())
                .map(|(i, _)| HoverTarget::Incense(i)),
        );
        out
    }

    /// Move the inspected thing by `delta` places, wrapping round.
    fn step_inspect(&mut self, delta: i32) {
        let targets = self.inspect_targets();
        let n = targets.len() as i32;
        let at = self
            .inspect
            .and_then(|t| targets.iter().position(|x| *x == t));
        self.inspect = match at {
            Some(i) if n > 0 => Some(targets[(i as i32 + delta).rem_euclid(n) as usize]),
            _ => targets.first().copied(),
        };
    }

    /// Keys while inspecting: they move along the list or leave, and do nothing else, so a
    /// card is never played by accident.
    fn on_inspect_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Tab | KeyCode::Right | KeyCode::Down | KeyCode::Char('l' | 'j') => {
                self.step_inspect(1)
            }
            KeyCode::BackTab | KeyCode::Left | KeyCode::Up | KeyCode::Char('h' | 'k') => {
                self.step_inspect(-1)
            }
            KeyCode::Esc | KeyCode::Char('i') => self.inspect = None,
            _ => {}
        }
    }

    fn hover_target_at(&self, x: u16, y: u16) -> Option<HoverTarget> {
        match self.hit_at(x, y)? {
            Hit::Enemy(i)
                if self
                    .session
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

    /// Whether the game can be quit (a web page cannot close itself): when it cannot, no
    /// screen offers Quit and `q` never leaves the game.
    pub fn set_can_quit(&mut self, can: bool) {
        self.session.can_quit = can;
    }

    pub fn set_anim_speed(&mut self, speed: AnimSpeed) {
        self.anim.set_speed(speed);
        self.prev_frame = None;
    }

    /// Advance animations by `dt_ms`.
    pub fn tick(&mut self, dt_ms: u64) {
        self.clock += dt_ms;
        // The run's clock stops once it is over.
        self.session.add_play_time(dt_ms);
        self.anim.tick(dt_ms, &self.anchors);
        if self
            .flourish
            .is_some_and(|(_, t0)| self.clock.saturating_sub(t0) >= crate::view::PLANT_MS)
        {
            self.finish_flourish();
        }
        if let Some(pop) = self.upgrade_pop.as_mut() {
            pop.tick(self.clock, self.anim.speed());
            if pop.is_done() {
                self.upgrade_pop = None;
            }
        }
    }

    /// Something is moving, so the screen should redraw quickly. The ancient is
    /// always moving a little: blinking, breathing, smoking.
    pub fn animating(&self) -> bool {
        self.anim.busy()
            || self.upgrade_pop.is_some()
            || (self.anim.enabled()
                && self.session.mode == Mode::Run
                && self.session.screen() == Screen::Ancient)
            || (self.anim.enabled()
                && self.session.mode == Mode::Library
                && (self.lib_ui.art || self.session.ui.library.tab == LibTab::Enemies))
    }

    /// The ancient has planted their staff: now the offer is taken.
    fn finish_flourish(&mut self) {
        let Some((choice, _)) = self.flourish.take() else {
            return;
        };
        self.activate_now(choice);
        self.start_fight_if_due();
        self.session.after_input();
        self.flush_anim();
    }

    /// Hand the fight's new events to the animator.
    fn flush_anim(&mut self) {
        let Some(ui) = self.session.combat.as_mut() else {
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
        self.session.score()
    }

    /// Begin a fresh run with the menu's seed.
    pub fn start_run(&mut self) {
        self.begin_ui();
        self.session.start_run();
    }

    /// Pick up the saved run, if there is one.
    pub fn continue_run(&mut self) {
        for event in self.session.apply(Command::Continue) {
            self.on_game_event(event, None);
        }
    }

    /// What a screen does about something the session says happened.
    fn on_game_event(&mut self, event: GameEvent, claimed_spot: Option<Rect>) {
        match event {
            GameEvent::Claimed { kind, .. } => self.animate_claim(kind, claimed_spot),
            GameEvent::AskNewRun => self.confirm_sel = ConfirmSel::No,
            GameEvent::RunResumed => self.begin_ui(),
            GameEvent::LeftRun => self.leave_run_ui(),
            GameEvent::Opened(Mode::Library) => self.lib_ui = LibraryUi::default(),
            GameEvent::Opened(_) => {}
            GameEvent::PreviewCleared(i) => self.cursor = i,
            GameEvent::PreviewShown(_) => {}
            // The fight's events are queued for the animator in the fight itself.
            // Nothing else on screen reacts to these yet.
            GameEvent::Entered(_)
            | GameEvent::Returned
            | GameEvent::Combat(_)
            | GameEvent::Bought { .. }
            | GameEvent::PoolChanged
            | GameEvent::Picked
            | GameEvent::IncenseBurned { .. }
            | GameEvent::ActChanged
            | GameEvent::Left => {}
            GameEvent::CardsUpgraded(cards) => self.show_upgrades_popup(cards),
        }
    }

    /// Cards were upgraded outside a fight: show each one, over whatever else is playing
    /// (a claim's flight runs underneath at the same time). Nothing with animations off.
    fn show_upgrades_popup(&mut self, cards: Vec<UpgradedCard>) {
        if !self.anim.enabled() || cards.is_empty() || self.session.screen() == Screen::Combat {
            return;
        }
        match self.upgrade_pop.as_mut() {
            Some(pop) => pop.extend(cards),
            None => self.upgrade_pop = Some(UpgradePop::new(cards, self.clock)),
        }
    }

    /// While the upgrade pop-up plays, keys and clicks go to it and not to the screen under
    /// it: a press moves to the next card, Esc ends them all. Quitting still works. Returns
    /// whether the event was taken.
    fn upgrade_pop_input(&mut self, event: &Event) -> bool {
        let Some(pop) = self.upgrade_pop.as_mut() else {
            return false;
        };
        match event {
            Event::Key(k) if k.kind == KeyEventKind::Press => {
                if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
                    return false;
                }
                if k.code == KeyCode::Esc {
                    pop.skip_all();
                } else {
                    pop.skip_one(self.clock);
                }
            }
            Event::Mouse(m) => {
                if matches!(m.kind, MouseEventKind::Down(_)) {
                    pop.skip_one(self.clock);
                }
            }
            _ => return false,
        }
        if pop.is_done() {
            self.upgrade_pop = None;
        }
        true
    }

    /// A run begins: nothing of the last one's screens stays open.
    fn begin_ui(&mut self) {
        self.cursor = 0;
        self.map_armed = None;
        self.close_overlay();
        self.confirm_quit = false;
        self.confirm_sel = ConfirmSel::No;
        self.options = None;
        self.incense_menu = None;
        self.hover = None;
    }

    /// Leave the current run saved for the main menu. Its seed stays in the seed field, so Start
    /// replays it; press `r` there for a new one.
    pub fn back_to_menu(&mut self) {
        for event in self.session.apply(Command::BackToMenu) {
            self.on_game_event(event, None);
        }
    }

    /// The run is over: nothing of its screens stays open, and its save goes.
    fn leave_run_ui(&mut self) {
        self.map_armed = None;
        self.close_overlay();
        self.confirm_quit = false;
        self.confirm_sel = ConfirmSel::No;
        self.options = None;
        self.incense_menu = None;
        self.hover = None;
        self.cursor = 0;
    }

    /// A fight or a pick the session started puts the highlight on top. The commands sync
    /// themselves; the call here also catches a run moved by hand (the UI tests do that).
    fn start_fight_if_due(&mut self) {
        let began = self.session.sync();
        if self.session.take_top() || began {
            self.cursor = 0;
        }
    }

    /// Hand the finished fight back to the run.
    fn hand_back_fight(&mut self) {
        let _ = self.session.apply(Command::LeaveFight);
        self.cursor = 0;
    }

    // ---- menus ----------------------------------------------------------

    /// Shut the card picker and put the cursor back on the way into it.
    fn cursor_to_rewards_entry(&mut self) {
        self.cursor = self
            .session
            .entries()
            .iter()
            .position(|e| e.choice == Command::RewardCards)
            .unwrap_or(0);
    }

    /// Show a claimed reward heading for the deck, the gold or the relics.
    fn animate_claim(&mut self, kind: ClaimKind, spot: Option<Rect>) {
        if !self.anim.enabled() {
            return;
        }
        let words = claim_float(kind).unwrap_or_default();
        match kind {
            ClaimKind::Card(card) => {
                if let Some(rect) = spot {
                    self.anim.fly_to_deck(card, rect);
                }
            }
            ClaimKind::Gold(_) => self.anim.float_at(words, theme::GOLD, Anchor::Gold),
            ClaimKind::Relic | ClaimKind::Incense => {
                self.anim.float_at(words, theme::ACCENT, Anchor::Relics)
            }
        }
    }

    /// The ancient plants their staff before an offer is taken. Any key skips it.
    fn flourish_due(&self, choice: Command) -> bool {
        matches!(choice, Command::Boon(_))
            && self.anim.enabled()
            && self.flourish.is_none()
            && self.session.screen() == Screen::Ancient
    }

    /// Where the card being claimed is on screen, before it disappears.
    fn claimed_spot(&self, choice: Command) -> Option<Rect> {
        if self.anim.enabled() && matches!(choice, Command::RewardCard(_)) {
            self.session
                .entries()
                .iter()
                .position(|e| e.choice == choice)
                .and_then(|idx| self.hits.iter().find(|h| h.hit == Hit::Choice(idx)))
                .map(|h| h.rect)
        } else {
            None
        }
    }

    fn activate_now(&mut self, choice: Command) {
        let claimed_spot = self.claimed_spot(choice);
        // The game's commands are done by the session; what a screen adds is below.
        let events = self.session.apply(choice);
        self.after_choice(choice, events, claimed_spot);
    }

    /// What a screen does once the session has done `choice`.
    fn after_choice(
        &mut self,
        choice: Command,
        events: Vec<GameEvent>,
        claimed_spot: Option<Rect>,
    ) {
        for event in events {
            self.on_game_event(event, claimed_spot);
        }
        // The settings are a screen's own state, not the game's.
        if choice == Command::OpenSettings {
            self.open_options();
        }
        // Buying keeps you in the shop and keeps your place in the list; the
        // main menu keeps its highlight too.
        if !matches!(
            choice,
            Command::BuyCard(_)
                | Command::BuyRelic(_)
                | Command::BuyIncense(_)
                | Command::BuyGray(_)
                | Command::OpenLibrary
                | Command::OpenHistory
                | Command::OpenSettings
                | Command::StartRun
                | Command::QuickPlay
                | Command::PoolToggle(_)
                | Command::TakeOffer(_)
        ) {
            self.cursor = 0;
        }
        self.start_fight_if_due();
    }

    // ---- main menu and library -------------------------------------------

    fn close_library(&mut self) {
        self.session.close_screen();
    }

    // ---- run history ------------------------------------------------------

    fn close_history(&mut self) {
        self.history_cmd(Command::SearchDone);
        self.session.close_screen();
    }

    /// Give the history the runs read from the database.
    pub fn set_history(&mut self, rows: Vec<RunSummary>) {
        self.session.set_history(rows);
    }

    /// Send a history command to the session.
    fn history_cmd(&mut self, cmd: Command) {
        let _ = self.session.apply(cmd);
    }

    fn on_history_key(&mut self, key: KeyEvent) {
        if self.session.ui.history.searching {
            match key.code {
                KeyCode::Char(c) if is_seed_char(c) => self.history_cmd(Command::SearchChar(c)),
                KeyCode::Backspace => self.history_cmd(Command::SearchBackspace),
                KeyCode::Enter => self.history_cmd(Command::SearchDone),
                KeyCode::Esc => self.history_cmd(Command::SearchCancel),
                _ => {}
            }
            return;
        }
        let page = HISTORY_ROWS as i32;
        match key.code {
            KeyCode::Esc | KeyCode::Backspace | KeyCode::Char('q') => self.close_history(),
            KeyCode::Char('s') => self.history_cmd(Command::HistoryChip(0)),
            KeyCode::Char('f') => self.history_cmd(Command::HistoryChip(1)),
            KeyCode::Char('/') => self.history_cmd(Command::HistoryChip(2)),
            KeyCode::Char('x') => self.history_cmd(Command::HistoryClear),
            KeyCode::Up | KeyCode::Char('k') => self.history_cmd(Command::HistoryMove(-1)),
            KeyCode::Down | KeyCode::Char('j') => self.history_cmd(Command::HistoryMove(1)),
            KeyCode::PageUp => self.history_cmd(Command::HistoryMove(-page)),
            KeyCode::PageDown => self.history_cmd(Command::HistoryMove(page)),
            KeyCode::Home => self.history_cmd(Command::HistoryMove(-i32::MAX / 2)),
            KeyCode::End => self.history_cmd(Command::HistoryMove(i32::MAX / 2)),
            _ => {}
        }
    }

    fn on_history_mouse(&mut self, m: MouseEvent) {
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                if let Some(Hit::HistRow(i)) = self.hit_at(m.column, m.row) {
                    self.history_cmd(Command::HistoryRow(i));
                }
            }
            MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                Some(Hit::HistRow(i)) => self.history_cmd(Command::HistoryRow(i)),
                Some(Hit::HistChip(i)) => self.history_cmd(Command::HistoryChip(i)),
                Some(Hit::LibBack) => self.close_history(),
                _ => self.history_cmd(Command::SearchDone),
            },
            MouseEventKind::Down(MouseButton::Right) => self.close_history(),
            MouseEventKind::ScrollUp => self.history_cmd(Command::HistoryMove(-3)),
            MouseEventKind::ScrollDown => self.history_cmd(Command::HistoryMove(3)),
            _ => {}
        }
    }

    /// Replace the seed field with a fresh random seed.
    pub fn randomize_seed(&mut self) {
        self.session.randomize_seed();
    }

    /// Type into the seed field. `true` if it was being edited (and took the key).
    fn edit_seed_key(&mut self, key: KeyEvent) -> bool {
        if self.session.menu.editing.is_none() {
            return false;
        }
        match key.code {
            KeyCode::Char(c) => self.session.type_seed_char(c),
            KeyCode::Backspace => self.session.seed_backspace(),
            KeyCode::Enter => self.session.commit_seed(),
            KeyCode::Esc => self.session.cancel_seed_edit(),
            _ => {}
        }
        true
    }

    /// Step the chosen character by `delta`, wrapping.
    fn step_character(&mut self, delta: i32) {
        self.session.step_character(delta);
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
            KeyCode::Char('e') => self.session.start_seed_edit(),
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Backspace => self.session.close_screen(),
            _ => {}
        }
    }

    fn on_new_run_mouse(&mut self, m: MouseEvent) {
        let hit = self.hit_at(m.column, m.row);
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {}
            MouseEventKind::Down(MouseButton::Left) => {
                self.session.notice = None;
                if self.session.menu.editing.is_some() {
                    self.session.commit_seed();
                    if self.session.menu.editing.is_some() {
                        return;
                    }
                }
                match hit {
                    Some(Hit::CharPick(i)) => self.session.choose_character(i),
                    Some(Hit::CharSeed) => self.session.start_seed_edit(),
                    Some(Hit::CharBegin) => self.start_run(),
                    Some(Hit::CharBack) => self.session.close_screen(),
                    _ => {}
                }
            }
            MouseEventKind::Down(MouseButton::Right) => self.session.close_screen(),
            MouseEventKind::ScrollUp => self.step_character(-1),
            MouseEventKind::ScrollDown => self.step_character(1),
            _ => {}
        }
    }

    fn on_title_key(&mut self, key: KeyEvent) {
        if self.session.ui.confirm_new {
            return self.on_confirm_new_key(key.code);
        }
        if self.options.is_some() {
            return self.on_options_key(key.code);
        }
        let len = self.session.entries().len();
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
            KeyCode::Char('q') => {
                let _ = self.session.apply(Command::Quit);
            }
            _ => {}
        }
    }

    fn lib_columns(&self) -> usize {
        if self.session.ui.library.tab == LibTab::Cards {
            LIB_CARD_COLS
        } else {
            1
        }
    }

    /// Send a library command to the session.
    fn lib_cmd(&mut self, cmd: Command) {
        let before = self.lib_selection();
        let _ = self.session.apply(cmd);
        // A different entry (or another enemy under the same cursor, after a filter change)
        // starts on its first animation (`idle`).
        if before != self.lib_selection() {
            self.lib_ui.enemy_anim = 0;
            self.lib_ui.enemy_anim_t0 = self.clock;
        }
    }

    /// What the library has selected: the tab, the cursor and, on the enemies tab, which enemy.
    fn lib_selection(&self) -> (LibTab, usize, Option<EnemyKind>) {
        let l = &self.session.ui.library;
        let kind = (l.tab == LibTab::Enemies)
            .then(|| self.library_enemies().get(l.cursor).copied())
            .flatten();
        (l.tab, l.cursor, kind)
    }

    /// Move the library cursor by `delta` items (the session keeps it on screen).
    fn lib_move(&mut self, delta: i32) {
        self.lib_cmd(Command::LibraryMove(delta));
    }

    /// The library's cards, filtered and sorted.
    pub fn library_cards(&self) -> Vec<CardRef> {
        let l = &self.session.ui.library;
        l.cards.list(l.upgraded)
    }

    /// The library's relics, filtered.
    pub fn library_relics(&self) -> Vec<RelicId> {
        self.session.ui.library.relics.apply()
    }

    /// The library's enemies, filtered and sorted.
    pub fn library_enemies(&self) -> Vec<EnemyKind> {
        self.session.ui.library.enemies.apply()
    }

    /// The library's incense, filtered.
    pub fn library_incense(&self) -> Vec<gloam_core::incense::IncenseId> {
        self.session.ui.library.incense.apply()
    }

    /// The library's statuses and card words, filtered.
    pub fn library_effects(&self) -> Vec<gloam_middle::library::EffectItem> {
        self.session.ui.library.effects.apply()
    }

    /// How many things the open library tab lists.
    pub fn library_len(&self) -> usize {
        self.session.library_len()
    }

    /// The open tab's filters, if it has a filter column.
    pub fn lib_filters(&self) -> Option<&dyn gloam_middle::library::Filters> {
        self.session.ui.library.filters()
    }

    /// The pressable items of the filter column, as (group, item).
    pub fn lib_filter_items(&self) -> Vec<(usize, usize)> {
        self.lib_filters()
            .map_or_else(Vec::new, |f| gloam_middle::library::items(&f.groups()))
    }

    /// Whether the open tab has a filter column.
    pub fn lib_has_filters(&self) -> bool {
        !self.session.library_filter_rows().is_empty()
    }

    /// Press the item of the filter column with this index.
    fn lib_press_filter(&mut self, index: usize) {
        self.lib_cmd(Command::LibraryFilter(index));
        self.lib_ui.list_top = 0;
    }

    /// Put every filter box of the open tab back to off.
    fn lib_clear_filters(&mut self) {
        self.lib_cmd(Command::LibraryClearFilters);
        self.lib_ui.list_top = 0;
    }

    /// Step the sort (0), type filter (1) or rarity filter (2) of the deck viewer.
    fn cycle_view(&mut self, which: usize) {
        if self.session.ui.viewer.open == Some(Overlay::Deck) {
            let _ = self.session.apply(Command::ViewerSort(which));
            self.overlay_cursor = 0;
        }
    }

    fn lib_set_tab(&mut self, tab: LibTab) {
        let at = LibTab::ALL.iter().position(|t| *t == tab).unwrap_or(0);
        self.lib_cmd(Command::LibraryTab(at));
        self.lib_ui = LibraryUi {
            enemy_anim_t0: self.clock,
            ..LibraryUi::default()
        };
    }

    fn lib_cycle_tab(&mut self, delta: i32) {
        let i = LibTab::ALL
            .iter()
            .position(|t| *t == self.session.ui.library.tab)
            .unwrap_or(0) as i32;
        let n = LibTab::ALL.len() as i32;
        self.lib_set_tab(LibTab::ALL[(i + delta).rem_euclid(n) as usize]);
    }

    fn on_library_key(&mut self, key: KeyEvent) {
        let cols = self.lib_columns() as i32;
        let cards = self.session.ui.library.tab == LibTab::Cards;
        // An ancient's whole picture: any of the usual ways out closes it.
        if self.lib_ui.art {
            if matches!(
                key.code,
                KeyCode::Esc | KeyCode::Enter | KeyCode::Backspace | KeyCode::Char('q' | ' ')
            ) {
                self.lib_ui.art = false;
                self.lib_ui.picked = None;
            }
            return;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Backspace | KeyCode::Char('q') => self.close_library(),
            KeyCode::Tab => self.lib_cycle_tab(1),
            KeyCode::BackTab => self.lib_cycle_tab(-1),
            KeyCode::Char('u') => self.lib_cmd(Command::LibraryUpgraded),
            KeyCode::Char('1') => self.lib_set_tab(LibTab::Cards),
            KeyCode::Char('2') => self.lib_set_tab(LibTab::Relics),
            KeyCode::Char('3') => self.lib_set_tab(LibTab::Enemies),
            KeyCode::Char('4') => self.lib_set_tab(LibTab::Ancients),
            KeyCode::Char('5') => self.lib_set_tab(LibTab::Characters),
            KeyCode::Char('6') => self.lib_set_tab(LibTab::Incense),
            KeyCode::Char('7') => self.lib_set_tab(LibTab::Effects),
            KeyCode::Char('8') => self.lib_set_tab(LibTab::Encounters),
            KeyCode::Char('9') => self.lib_set_tab(LibTab::Guide),
            // A long entry (a guide page, an encounter) scrolls under the list.
            KeyCode::PageDown => self.lib_cmd(Command::LibraryScroll(LIB_SCROLL_STEP)),
            KeyCode::PageUp => self.lib_cmd(Command::LibraryScroll(-LIB_SCROLL_STEP)),
            KeyCode::Enter if self.session.ui.library.tab == LibTab::Ancients => {
                self.lib_ui.art = true
            }
            KeyCode::Char('c') => self.lib_clear_filters(),
            // On the enemies tab `a` plays the next of the enemy's animations.
            KeyCode::Char('a') if self.session.ui.library.tab == LibTab::Enemies => {
                self.lib_ui.enemy_anim = self.lib_ui.enemy_anim.wrapping_add(1);
                self.lib_ui.enemy_anim_t0 = self.clock;
            }
            // `f` flips between the list and the filter column.
            KeyCode::Char('f') => {
                self.lib_cmd(Command::LibraryFocus(match self.session.ui.library.focus {
                    LibFocus::List => LibFocus::Filters,
                    LibFocus::Filters => LibFocus::List,
                }))
            }
            _ if self.session.ui.library.focus == LibFocus::Filters => {
                self.on_library_filter_key(key)
            }
            // Left from the first card column (or from any list with a filter column).
            KeyCode::Left | KeyCode::Char('h')
                if self.lib_has_filters()
                    && (!cards
                        || self
                            .session
                            .ui
                            .library
                            .cursor
                            .is_multiple_of(self.lib_columns())) =>
            {
                self.lib_cmd(Command::LibraryFocus(LibFocus::Filters))
            }
            KeyCode::Left | KeyCode::Char('h') if cards => self.lib_move(-1),
            KeyCode::Right | KeyCode::Char('l') if cards => self.lib_move(1),
            KeyCode::Left | KeyCode::Char('h') => self.lib_cycle_tab(-1),
            KeyCode::Right | KeyCode::Char('l') => self.lib_cycle_tab(1),
            KeyCode::Up | KeyCode::Char('k') => self.lib_move(-cols),
            KeyCode::Down | KeyCode::Char('j') => self.lib_move(cols),
            KeyCode::Home => self.lib_move(i32::MIN / 2),
            KeyCode::End => self.lib_move(i32::MAX / 2),
            _ => {}
        }
    }

    /// Keys while the filter column has the focus: up and down move, space or Enter presses,
    /// right goes back to the list.
    fn on_library_filter_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.lib_cmd(Command::LibraryFilterMove(-1)),
            KeyCode::Down | KeyCode::Char('j') => self.lib_cmd(Command::LibraryFilterMove(1)),
            KeyCode::Home => self.lib_cmd(Command::LibraryFilterMove(i32::MIN / 2)),
            KeyCode::End => self.lib_cmd(Command::LibraryFilterMove(i32::MAX / 2)),
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.lib_press_filter(self.session.ui.library.filter_cursor)
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Left | KeyCode::Char('h') => {
                self.lib_cmd(Command::LibraryFocus(LibFocus::List))
            }
            _ => {}
        }
    }

    fn activate_cursor(&mut self) {
        let entries = self.session.entries();
        let Some(entry) = entries.get(self.cursor) else {
            return;
        };
        let (choice, enabled) = (entry.choice, entry.enabled);
        if enabled && self.flourish_due(choice) {
            self.flourish = Some((choice, self.clock));
            return;
        }
        let claimed_spot = self.claimed_spot(choice);
        // The session refuses, previews or does the choice; a refusal left its notice.
        let Ok(events) = self.session.choose(self.cursor) else {
            return;
        };
        // Showing or putting away the upgrade preview is all there is to it.
        if events
            .iter()
            .any(|e| matches!(e, GameEvent::PreviewShown(_) | GameEvent::PreviewCleared(_)))
        {
            for event in events {
                self.on_game_event(event, None);
            }
            return;
        }
        self.after_choice(choice, events, claimed_spot);
    }

    // ---- map ------------------------------------------------------------

    fn enter_cursor_node(&mut self) {
        self.map_armed = None;
        let nodes = self.session.available_nodes();
        let Some(&id) = nodes.get(self.cursor) else {
            return;
        };
        for event in self.session.apply(Command::EnterNode(id)) {
            if matches!(event, GameEvent::Entered(_)) {
                self.cursor = 0;
            }
            self.on_game_event(event, None);
        }
    }

    /// The room a tap chose, while it still waits for the second: on the map, from where
    /// you stand now, and still a room you can enter.
    pub fn armed_room(&self) -> Option<NodeId> {
        let (from, room) = self.map_armed?;
        let nodes = self.session.available_nodes();
        (self.session.mode == Mode::Run
            && self.session.screen() == Screen::Map
            && self.session.options.confirm_cards()
            && from == self.session.run.position
            && nodes.get(self.cursor) == Some(&room))
        .then_some(room)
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
        // A tap waiting to be confirmed lasts only while it is still the choice on the map:
        // leaving the map (for the rewards, the menu, a new run) or the option forgets it.
        if self.armed_room().is_none() {
            self.map_armed = None;
        }
        // A key held with Ctrl or Alt is not the game's (Ctrl+E is not E): only Ctrl-C counts.
        if let Event::Key(k) = event
            && (k.modifiers.contains(KeyModifiers::CONTROL)
                || k.modifiers.contains(KeyModifiers::ALT))
            && !(k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c'))
        {
            return;
        }
        // Behind the "Terminal too small" notice nothing may react, but Ctrl-C still quits
        // and the quit dialog (drawn over the notice) still works.
        if self.too_small && !self.confirm_quit {
            let ctrl_c = matches!(event, Event::Key(k)
                if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c'));
            if !ctrl_c {
                return;
            }
        }
        if self.upgrade_pop_input(event) {
            return;
        }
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
        // Reaching for the mouse ends inspecting.
        if matches!(event, Event::Mouse(m) if matches!(m.kind, MouseEventKind::Down(MouseButton::Left)))
        {
            self.inspect = None;
        }
        match event {
            Event::Key(k) if k.kind == KeyEventKind::Press => self.on_key(*k),
            Event::Mouse(m) => self.on_mouse(*m),
            _ => {}
        }
        self.start_fight_if_due();
        if self.inspect.is_some() && !self.can_inspect() {
            self.inspect = None;
        }
        self.session.after_input();
        self.update_tip(event);
        self.flush_anim();
    }

    fn on_key(&mut self, key: KeyEvent) {
        self.session.notice = None;
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            // Outside a run there is nothing to lose. A second Ctrl-C while
            // asking means yes.
            if self.session.mode != Mode::Run || self.confirm_quit {
                let _ = self.session.apply(Command::Quit);
            } else {
                self.ask_to_quit();
            }
            return;
        }
        match self.session.mode {
            Mode::Menu => return self.on_title_key(key),
            Mode::NewRun => return self.on_new_run_key(key),
            Mode::Library => return self.on_library_key(key),
            Mode::History => return self.on_history_key(key),
            Mode::Run => {}
        }
        if key.code == KeyCode::Esc && self.can_cancel() {
            return self.cancel();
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
        if self.session.ui.viewer.open.is_some() {
            if key.code == KeyCode::Char('u') {
                let _ = self.session.apply(Command::ViewerUpgrades);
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
                    | KeyCode::Char('R')
                    | KeyCode::Char('c')
                    | KeyCode::Char(' ')
            ) {
                self.close_overlay();
            }
            return;
        }
        // Inspecting takes every key (Esc leaves): nothing is played or opened by accident.
        if self.inspect.is_some() {
            self.on_inspect_key(key.code);
            return;
        }
        match key.code {
            KeyCode::Char('i') if self.can_inspect() => {
                self.hover = None;
                self.step_inspect(1);
                return;
            }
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
            KeyCode::Char('p') if self.session.combat.is_some() => {
                self.open_overlay(Overlay::Piles);
                return;
            }
            KeyCode::Char('m') => {
                self.open_overlay(Overlay::Map);
                return;
            }
            // R = your relics (r is going back, on the map).
            KeyCode::Char('R') => {
                self.open_overlay(Overlay::Relics);
                return;
            }
            // c = the combat log, scrolled back from the newest line.
            KeyCode::Char('c') if self.session.combat.is_some() => {
                self.open_overlay(Overlay::Log);
                return;
            }
            _ => {}
        }
        match self.session.screen() {
            Screen::Combat => self.on_combat_key(key.code),
            Screen::Map => self.on_map_key(key.code),
            _ => self.on_menu_key(key.code),
        }
    }

    fn open_overlay(&mut self, which: Overlay) {
        let _ = self.session.apply(Command::OpenViewer(which));
        self.overlay_cursor = 0;
    }

    fn close_overlay(&mut self) {
        let _ = self.session.apply(Command::CloseViewer);
    }

    /// How many distinct cards the viewer is showing right now.
    pub fn overlay_len(&self) -> usize {
        self.session.viewer_cards().len()
    }

    /// The cards the viewer lists.
    pub fn overlay_cards(&self) -> Vec<CardRef> {
        self.session
            .viewer_cards()
            .into_iter()
            .map(|(c, _)| c)
            .collect()
    }

    fn overlay_set_tab(&mut self, tab: usize) {
        if self.session.ui.viewer.open == Some(Overlay::Piles) {
            let _ = self.session.apply(Command::ViewerTab(tab));
            self.overlay_cursor = 0;
        }
    }

    /// Move around the deck / piles viewer. True if the key was used.
    fn on_overlay_key(&mut self, code: KeyCode) -> bool {
        let open = self.session.ui.viewer.open;
        if open == Some(Overlay::Log) {
            return self.on_log_key(code);
        }
        if open == Some(Overlay::Map) {
            return self.on_map_viewer_key(code);
        }
        if open == Some(Overlay::Relics) {
            return self.on_relics_key(code);
        }
        let len = self.overlay_len() as i32;
        let cols = LIB_COLS as i32;
        let tab = self.session.ui.viewer.tab;
        let smooth = self.session.options.scroll_smooth();
        let page = self.session.ui.viewer.grid.page_items() as i32;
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
            // A page of card rows (smooth scrolling only: with whole rows these did nothing).
            KeyCode::PageUp if smooth => step(self, -page),
            KeyCode::PageDown if smooth => step(self, page),
            KeyCode::Char('s') if open == Some(Overlay::Deck) => self.cycle_view(0),
            KeyCode::Char('f') if open == Some(Overlay::Deck) => self.cycle_view(1),
            KeyCode::Char('r') if open == Some(Overlay::Deck) => self.cycle_view(2),
            KeyCode::Tab if open == Some(Overlay::Piles) => self.overlay_set_tab((tab + 1) % 3),
            KeyCode::BackTab if open == Some(Overlay::Piles) => self.overlay_set_tab((tab + 2) % 3),
            KeyCode::Char(c @ '1'..='3') if open == Some(Overlay::Piles) => {
                self.overlay_set_tab(c as usize - '1' as usize)
            }
            _ => return false,
        }
        true
    }

    /// The scroll of the map being shown: the viewer's own when it is open.
    fn map_scroll_mut(&mut self) -> &mut gloam_middle::scroll::Scroll {
        let ui = &mut self.session.ui;
        if ui.viewer.open == Some(Overlay::Map) {
            &mut ui.viewer.grid
        } else {
            &mut ui.map_scroll
        }
    }

    /// Scroll the map: a wheel tick of rows (smooth scrolling), or a floor.
    fn scroll_map(&mut self, ticks: i32) {
        let smooth = self.session.options.scroll_smooth();
        let scroll = self.map_scroll_mut();
        if smooth {
            scroll.wheel(ticks);
        } else {
            scroll.by(ticks * crate::view::map::FLOOR_ROWS as i32);
        }
    }

    /// Scroll the map viewer: a floor, or a page. True if the key was used.
    fn on_map_viewer_key(&mut self, code: KeyCode) -> bool {
        let floor = crate::view::map::FLOOR_ROWS as i32;
        let scroll = self.map_scroll_mut();
        match code {
            KeyCode::Up | KeyCode::Char('k') => scroll.by(-floor),
            KeyCode::Down | KeyCode::Char('j') => scroll.by(floor),
            KeyCode::PageUp => scroll.page(-1),
            KeyCode::PageDown => scroll.page(1),
            KeyCode::Home => scroll.to_start(),
            KeyCode::End => scroll.to_end(),
            _ => return false,
        }
        true
    }

    /// Scroll the relics window: a row, or a page. True if the key was used.
    fn on_relics_key(&mut self, code: KeyCode) -> bool {
        let scroll = &mut self.session.ui.viewer.grid;
        match code {
            KeyCode::Up | KeyCode::Char('k') => scroll.by(-1),
            KeyCode::Down | KeyCode::Char('j') => scroll.by(1),
            KeyCode::PageUp => scroll.page(-1),
            KeyCode::PageDown => scroll.page(1),
            KeyCode::Home => scroll.to_start(),
            KeyCode::End => scroll.to_end(),
            _ => return false,
        }
        true
    }

    /// Scroll the combat log. True if the key was used. (The middle clamps the far end.)
    fn on_log_key(&mut self, code: KeyCode) -> bool {
        const PAGE: i32 = 10;
        let by = match code {
            KeyCode::Up | KeyCode::Char('k') => 1,
            KeyCode::Down | KeyCode::Char('j') => -1,
            KeyCode::PageUp => PAGE,
            KeyCode::PageDown => -PAGE,
            KeyCode::Home => i32::MAX / 2,
            KeyCode::End => i32::MIN / 2,
            _ => return false,
        };
        let _ = self.session.apply(Command::ScrollLog(by));
        true
    }

    fn on_overlay_mouse(&mut self, m: MouseEvent) {
        if self.session.ui.viewer.open == Some(Overlay::Log)
            && matches!(
                m.kind,
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
            )
        {
            let by = if m.kind == MouseEventKind::ScrollUp {
                3
            } else {
                -3
            };
            let _ = self.session.apply(Command::ScrollLog(by));
            return;
        }
        if self.session.ui.viewer.open == Some(Overlay::Map)
            && matches!(
                m.kind,
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
            )
        {
            self.scroll_map(if m.kind == MouseEventKind::ScrollUp {
                -1
            } else {
                1
            });
            return;
        }
        if self.session.ui.viewer.open == Some(Overlay::Relics)
            && matches!(
                m.kind,
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
            )
        {
            let ticks = if m.kind == MouseEventKind::ScrollUp {
                -1
            } else {
                1
            };
            self.session.ui.viewer.grid.wheel(ticks);
            return;
        }
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                if let Some(Hit::LibItem(i)) = self.hit_at(m.column, m.row) {
                    self.overlay_cursor = i;
                    // Pointing at a card that is cut off does not scroll it into view.
                    self.session.ui.viewer.grid.look(i);
                }
            }
            MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                Some(Hit::LibTab(i)) => self.overlay_set_tab(i),
                Some(Hit::View(i)) => self.cycle_view(i),
                Some(Hit::LibItem(i)) => {
                    self.overlay_cursor = i;
                    self.session.ui.viewer.grid.look(i);
                }
                // Anywhere else closes it.
                _ => self.close_overlay(),
            },
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
                if self.session.options.scroll_smooth() =>
            {
                let ticks = if m.kind == MouseEventKind::ScrollUp {
                    -1
                } else {
                    1
                };
                let _ = self.session.apply(Command::WheelGrid(ticks));
            }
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

    /// How many rows the options show: the main menu has no run to leave.
    pub fn option_rows(&self) -> usize {
        match (self.session.mode == Mode::Run, self.session.can_quit) {
            (true, true) => OPTION_ROWS,
            // Without Quit game the last row is Main menu.
            (true, false) => OPT_QUIT,
            (false, _) => OPT_ABANDON,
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
            // The wheel moves the row, as Up and Down do.
            MouseEventKind::ScrollUp => self.on_options_key(KeyCode::Up),
            MouseEventKind::ScrollDown => self.on_options_key(KeyCode::Down),
            _ => {}
        }
    }

    fn open_options(&mut self) {
        self.options = Some(0);
        self.close_overlay();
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
            OPT_CONFIRM => {
                let _ = self
                    .session
                    .apply(Command::StepSetting(gloam_middle::options::CONFIRM_CARDS));
            }
            OPT_SCROLL => {
                let _ = self
                    .session
                    .apply(Command::StepSetting(gloam_middle::options::SCROLLING));
            }
            OPT_BAR => {
                let _ = self
                    .session
                    .apply(Command::StepSetting(gloam_middle::options::TOP_BAR));
            }
            OPT_QUIT if !self.session.can_quit => {}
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
            KeyCode::Char('q') if self.session.mode == Mode::Run => {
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

    /// Whether a run's screen has something to back out of: what the Cancel button, Esc
    /// and a right click all do. The other screens have a back button of their own.
    pub fn can_cancel(&self) -> bool {
        self.session.mode == Mode::Run
            && (self.confirm_quit
                || self.inspect.is_some()
                || self.options.is_some()
                || self.incense_menu.is_some()
                || self.session.ui.viewer.open.is_some()
                || self
                    .session
                    .combat
                    .as_ref()
                    .is_some_and(|ui| ui.targeting.is_some() || ui.confirming.is_some())
                || self.session.picking.is_some()
                || (self.session.screen() == Screen::Rewards && self.session.cards_open()))
    }

    /// Back out of the topmost thing that is open: the quit question, the options, the
    /// incense menu, a viewer, the aim or the card that waits to be confirmed, a deck pick,
    /// the card picker of the spoils. Esc, a right click and the Cancel button all come
    /// here.
    fn cancel(&mut self) {
        if self.confirm_quit {
            self.confirm_quit = false;
        } else if self.inspect.is_some() {
            self.inspect = None;
        } else if self.options.is_some() {
            self.options = None;
        } else if self.incense_menu.is_some() {
            self.incense_menu = None;
        } else if self.session.ui.viewer.open.is_some() {
            self.close_overlay();
        } else if self
            .session
            .combat
            .as_ref()
            .is_some_and(|ui| ui.targeting.is_some() || ui.confirming.is_some())
        {
            self.combat_command(CombatCommand::CancelTargeting);
        } else if self.session.picking.is_some() {
            self.cancel_pick();
        } else if self.session.screen() == Screen::Rewards && self.session.cards_open() {
            let _ = self.session.apply(Command::CloseSpoils);
            self.cursor_to_rewards_entry();
        }
    }

    fn ask_to_quit(&mut self) {
        self.confirm_quit = true;
        self.confirm_sel = ConfirmSel::No;
        self.close_overlay();
    }

    fn confirm(&mut self, sel: ConfirmSel) {
        match sel {
            ConfirmSel::Yes if !self.session.can_quit => {}
            ConfirmSel::Yes => {
                let _ = self.session.apply(Command::QuitGame);
            }
            ConfirmSel::Menu => self.back_to_menu(),
            ConfirmSel::No => self.confirm_quit = false,
        }
    }

    fn on_confirm_key(&mut self, code: KeyCode) {
        use ConfirmSel::*;
        let order: &[ConfirmSel] = if self.session.can_quit {
            &[Yes, Menu, No]
        } else {
            &[Menu, No]
        };
        let last = order.len() - 1;
        let at = order
            .iter()
            .position(|s| *s == self.confirm_sel)
            .unwrap_or(last);
        match code {
            KeyCode::Char('y') | KeyCode::Char('Y') => self.confirm(Yes),
            KeyCode::Char('m') | KeyCode::Char('M') => self.confirm(Menu),
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => self.confirm(No),
            KeyCode::Left | KeyCode::Char('h') => self.confirm_sel = order[at.saturating_sub(1)],
            KeyCode::Right | KeyCode::Char('l') => self.confirm_sel = order[(at + 1).min(last)],
            KeyCode::Tab => self.confirm_sel = order[(at + 1) % order.len()],
            KeyCode::Enter | KeyCode::Char(' ') => self.confirm(self.confirm_sel),
            _ => {}
        }
    }

    /// Keys while choosing a card from the deck: a grid, or (for an upgrade
    /// that was picked) the card beside what it becomes.
    fn on_pick_key(&mut self, code: KeyCode) {
        let len = self.session.entries().len();
        let back = len.saturating_sub(1);
        if let Some(i) = self.session.upgrade_preview() {
            match code {
                KeyCode::Left | KeyCode::Char('h') => self.cursor = i,
                KeyCode::Right | KeyCode::Char('l') => self.cursor = back,
                KeyCode::Enter | KeyCode::Char(' ') => self.activate_cursor(),
                KeyCode::Esc => self.cancel_pick(),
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
            KeyCode::PageUp | KeyCode::PageDown if self.session.options.scroll_smooth() => {
                let page = self.session.ui.pick_grid.page_items() as i32;
                let by = if code == KeyCode::PageUp { -page } else { page };
                self.move_cursor(by, len);
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.activate_cursor(),
            KeyCode::Esc => self.cancel_pick(),
            _ => {}
        }
    }

    /// Back out of the deck pick; the highlight goes where the session says it belongs.
    fn cancel_pick(&mut self) {
        match self.session.cancel_pick() {
            PickCancel::Previewed(i) => self.cursor = i,
            PickCancel::Closed => self.cursor = 0,
            PickCancel::Refused | PickCancel::Nothing => {}
        }
    }

    fn on_menu_key(&mut self, code: KeyCode) {
        if self.session.picking.is_some() {
            return self.on_pick_key(code);
        }
        let len = self.session.entries().len();
        if self.session.screen() == Screen::QuickPool {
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
            KeyCode::Esc => {
                let picker_was_open =
                    self.session.screen() == Screen::Rewards && self.session.cards_open();
                let _ = self.session.apply(Command::CloseSpoils);
                if picker_was_open {
                    self.cursor_to_rewards_entry();
                }
            }
            KeyCode::Char('r') => self.go_back(),
            _ => {}
        }
    }

    fn on_map_key(&mut self, code: KeyCode) {
        let len = self.session.available_nodes().len();
        // A key choosing a room takes over from a tap waiting to be confirmed.
        if !matches!(code, KeyCode::PageUp | KeyCode::PageDown) {
            self.map_armed = None;
            // And the map scrolls back to where you stand, with the rooms on offer above it.
            self.session.ui.map_scroll.unfollow();
        }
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
            KeyCode::PageUp => self.session.ui.map_scroll.page(-1),
            KeyCode::PageDown => self.session.ui.map_scroll.page(1),
            // Go back for rewards you skipped, or into the room you left.
            KeyCode::Char('r') => self.go_back(),
            _ => {}
        }
    }

    /// Walk back into the shop or rest site that was just left.
    fn return_to_room(&mut self) {
        self.run_back(Command::ReturnToRoom);
    }

    /// The `r` key: the session decides what going back means on this screen.
    fn go_back(&mut self) {
        self.run_back(Command::GoBack);
    }

    fn run_back(&mut self, cmd: Command) {
        for event in self.session.apply(cmd) {
            if event == GameEvent::Returned {
                self.cursor = 0;
            }
            self.on_game_event(event, None);
        }
    }

    fn on_combat_key(&mut self, code: KeyCode) {
        let Some(ui) = self.session.combat.as_ref() else {
            return;
        };
        // Which keys mean what depends on what the fight asks; the fight does it.
        let cmd = if !ui.input_open() {
            // Over: the keys that leave it, and none of the others.
            if matches!(code, KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Esc) {
                self.hand_back_fight();
            }
            None
        } else if ui.offered().is_some() {
            match code {
                KeyCode::Left | KeyCode::Char('h') => Some(CombatCommand::MoveOffer(-1)),
                KeyCode::Right | KeyCode::Char('l') => Some(CombatCommand::MoveOffer(1)),
                KeyCode::Char(c @ '1'..='3') => {
                    Some(CombatCommand::ChooseOffered(c as usize - '1' as usize))
                }
                KeyCode::Enter | KeyCode::Char(' ') => {
                    Some(CombatCommand::ChooseOffered(ui.offer_cursor))
                }
                _ => None,
            }
        } else if ui.targeting.is_some() || ui.confirming.is_some() {
            match code {
                KeyCode::Left | KeyCode::Char('h') | KeyCode::Up | KeyCode::Char('k') => {
                    Some(CombatCommand::MoveTarget(-1))
                }
                KeyCode::Right
                | KeyCode::Char('l')
                | KeyCode::Down
                | KeyCode::Char('j')
                | KeyCode::Tab => Some(CombatCommand::MoveTarget(1)),
                KeyCode::Enter | KeyCode::Char(' ') => Some(CombatCommand::ConfirmTarget),
                KeyCode::Esc | KeyCode::Backspace => Some(CombatCommand::CancelTargeting),
                _ => None,
            }
        } else {
            match code {
                KeyCode::Left | KeyCode::Char('h') => Some(CombatCommand::MoveSelection(-1)),
                KeyCode::Right | KeyCode::Char('l') => Some(CombatCommand::MoveSelection(1)),
                KeyCode::Char(c) if c.is_ascii_digit() => {
                    let n = if c == '0' {
                        9
                    } else {
                        c as usize - '1' as usize
                    };
                    Some(CombatCommand::Select(n))
                }
                KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Up | KeyCode::Char('k') => {
                    Some(CombatCommand::PlaySelected)
                }
                KeyCode::Char('e') => Some(CombatCommand::EndTurn),
                _ => None,
            }
        };
        if let Some(cmd) = cmd {
            self.combat_command(cmd);
        }
    }

    /// Do a fight input. The fight's events stay queued in it for the animator.
    fn combat_command(&mut self, cmd: CombatCommand) {
        let _ = self.session.apply(Command::Combat(cmd));
    }

    fn hit_at(&self, x: u16, y: u16) -> Option<Hit> {
        self.hits
            .iter()
            .rev()
            .find(|h| crate::widgets::contains(h.rect, x, y))
            .map(|h| h.hit)
    }

    fn on_mouse(&mut self, m: MouseEvent) {
        match self.session.mode {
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
                Some(Hit::Node(i)) => self.session.run.available_nodes().get(i).copied(),
                _ => None,
            },
            _ => None,
        };
        // A right click, or a click on the Cancel button, backs out of whatever is open.
        let cancelling = match m.kind {
            MouseEventKind::Down(MouseButton::Right) => true,
            MouseEventKind::Down(MouseButton::Left) => {
                self.hit_at(m.column, m.row) == Some(Hit::Cancel)
            }
            _ => false,
        };
        if cancelling {
            self.cancel();
            return;
        }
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
        if self.session.ui.viewer.open.is_some() {
            return self.on_overlay_mouse(m);
        }
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => self.on_hover(m.column, m.row),
            MouseEventKind::Down(MouseButton::Left) => {
                self.session.notice = None;
                if self.session.ui.viewer.open.is_some() {
                    self.close_overlay();
                    return;
                }
                self.on_click(m.column, m.row);
            }
            MouseEventKind::ScrollUp => self.on_scroll(-1),
            MouseEventKind::ScrollDown => self.on_scroll(1),
            _ => {}
        }
    }

    fn on_title_mouse(&mut self, m: MouseEvent) {
        if self.session.ui.confirm_new {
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
                self.session.notice = None;
                if let Some(Hit::Choice(i)) = self.hit_at(m.column, m.row) {
                    self.cursor = i;
                    self.activate_cursor();
                }
            }
            MouseEventKind::ScrollUp => {
                let len = self.session.entries().len();
                self.move_cursor(-1, len);
            }
            MouseEventKind::ScrollDown => {
                let len = self.session.entries().len();
                self.move_cursor(1, len);
            }
            _ => {}
        }
    }

    /// Answer the question about throwing away the saved run: yes opens the start-run
    /// dialog.
    fn answer_new_run(&mut self, yes: bool) {
        self.confirm_sel = ConfirmSel::No;
        self.session.answer_new_run(yes);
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
        if self.lib_ui.art {
            if matches!(m.kind, MouseEventKind::Down(_)) {
                self.lib_ui.art = false;
                self.lib_ui.picked = None;
            }
            return;
        }
        match m.kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => match self.hit_at(m.column, m.row) {
                // Pointing at things moves the highlight, never the keyboard focus.
                Some(Hit::LibItem(i)) => self.lib_cmd(Command::LibrarySelect(i)),
                Some(Hit::LibFilter(i)) => self.lib_cmd(Command::LibraryFilterLook(i)),
                _ => {}
            },
            MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                Some(Hit::LibTab(i)) => self.lib_set_tab(LibTab::ALL[i.min(LibTab::ALL.len() - 1)]),
                // A second click on the same ancient opens their picture. Pointing at one
                // does not count as the first.
                Some(Hit::LibItem(i)) => {
                    self.lib_ui.art = self.session.ui.library.tab == LibTab::Ancients
                        && self.lib_ui.picked == Some(i);
                    self.lib_ui.picked = Some(i);
                    self.lib_cmd(Command::LibrarySelect(i));
                    self.lib_cmd(Command::LibraryFocus(LibFocus::List));
                }
                Some(Hit::LibArt) => self.lib_ui.art = true,
                Some(Hit::LibFilter(i)) => {
                    self.lib_cmd(Command::LibraryFocus(LibFocus::Filters));
                    self.lib_press_filter(i);
                }
                Some(Hit::LibBack) => self.close_library(),
                _ => {}
            },
            MouseEventKind::Down(MouseButton::Right) => self.close_library(),
            // The wheel scrolls the card grid a row at a time.
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
                if self.session.ui.library.tab == LibTab::Cards
                    && self.session.options.scroll_smooth() =>
            {
                let ticks = if m.kind == MouseEventKind::ScrollUp {
                    -1
                } else {
                    1
                };
                self.lib_cmd(Command::WheelGrid(ticks));
            }
            MouseEventKind::ScrollUp => self.lib_move(-(self.lib_columns() as i32)),
            MouseEventKind::ScrollDown => self.lib_move(self.lib_columns() as i32),
            _ => {}
        }
    }

    fn on_scroll(&mut self, delta: i32) {
        if self.session.ui.viewer.open.is_some() {
            return;
        }
        match self.session.screen() {
            Screen::Combat => {
                if let Some(ui) = self.session.combat.as_ref() {
                    let cmd = if ui.offered().is_some() {
                        CombatCommand::MoveOffer(delta)
                    } else if ui.targeting.is_some() || ui.confirming.is_some() {
                        CombatCommand::MoveTarget(delta)
                    } else {
                        CombatCommand::MoveSelection(delta)
                    };
                    self.combat_command(cmd);
                }
            }
            // The wheel (or a swipe) moves the map, not the choice: ←/→ do that.
            Screen::Map => self.scroll_map(delta),
            _ if self.session.picking.is_some() => {
                if self.session.upgrade_preview().is_none() {
                    if self.session.options.scroll_smooth() {
                        let _ = self.session.apply(Command::WheelGrid(delta));
                    } else {
                        let len = self.session.entries().len();
                        self.move_cursor(delta * LIB_COLS as i32, len);
                    }
                }
            }
            _ => {
                let len = self.session.entries().len();
                self.move_cursor(delta, len);
            }
        }
    }

    fn on_hover(&mut self, x: u16, y: u16) {
        if self.session.ui.viewer.open.is_some() {
            return;
        }
        let hit = self.hit_at(x, y);
        // Off the cards nothing is pointed at, so the hand rests. (While aiming, the aimed
        // card stays up.)
        if !matches!(hit, Some(Hit::Card(_))) {
            self.combat_command(CombatCommand::HoverAway);
        }
        match hit {
            Some(Hit::Card(i)) => self.combat_command(CombatCommand::HoverCard(i)),
            Some(Hit::Enemy(i)) => self.combat_command(CombatCommand::Target(i)),
            Some(Hit::Offer(i)) => self.combat_command(CombatCommand::HoverOffer(i)),
            // While a tapped room waits for its second tap, the pointer on its way to "go
            // in" does not move the choice.
            Some(Hit::Node(_)) if self.armed_room().is_some() => {}
            Some(Hit::Choice(i)) | Some(Hit::Node(i)) | Some(Hit::PoolCard(i)) => {
                self.cursor = i;
                // Pointing at a card that is cut off does not scroll it into view.
                self.session.ui.pick_grid.look(i);
            }
            Some(Hit::PoolConfirm) => self.cursor = self.session.run.quick_pool.len(),
            _ => {}
        }
    }

    fn on_click(&mut self, x: u16, y: u16) {
        let Some(hit) = self.hit_at(x, y) else {
            return;
        };
        match hit {
            // (Once the fight is over the session takes no card play: nothing to guard.)
            Hit::Card(i) => self.combat_command(CombatCommand::Play(i)),
            Hit::Enemy(i) => self.combat_command(CombatCommand::AimAndConfirm(i)),
            // Does nothing unless a card that works on you waits to be confirmed.
            Hit::Player => self.combat_command(CombatCommand::ClickPlayer),
            Hit::Offer(i) => {
                self.combat_command(CombatCommand::ChooseOffered(i));
            }
            Hit::EndTurn => {
                // The session still refuses an End Turn once the fight is over, with a line
                // in the log; the button is simply dead then, as it always was.
                if self
                    .session
                    .combat
                    .as_ref()
                    .is_some_and(|ui| ui.input_open())
                {
                    self.combat_command(CombatCommand::EndTurn);
                }
            }
            Hit::Anywhere => self.hand_back_fight(),
            Hit::Pile(kind) => {
                if self.session.combat.is_some() {
                    self.open_overlay(Overlay::Piles);
                    self.session.ui.viewer.tab = match kind {
                        PileKind::Draw => 0,
                        PileKind::Discard => 1,
                        PileKind::Exhaust => 2,
                    };
                }
            }
            // The message over the stage is the confirm button while a card waits.
            Hit::Message => {
                if self
                    .session
                    .combat
                    .as_ref()
                    .is_some_and(|ui| ui.confirming.is_some())
                {
                    self.combat_command(CombatCommand::ConfirmTarget);
                }
            }
            Hit::Cancel => self.cancel(),
            Hit::Energy => {}
            Hit::Log => {
                if self.session.combat.is_some() {
                    self.open_overlay(Overlay::Log);
                }
            }
            Hit::Deck => self.open_overlay(Overlay::Deck),
            Hit::MapButton => self.open_overlay(Overlay::Map),
            Hit::Return => self.return_to_room(),
            Hit::Options => self.open_options(),
            Hit::Incense(i) => self.open_incense_menu(i),
            // A relic, or the word before them: the relics window, where a finger can read them.
            Hit::Relic(_) | Hit::RelicsLabel => self.open_overlay(Overlay::Relics),
            Hit::OptRow(_) | Hit::IncenseRow(_) | Hit::Mush | Hit::MapNode(_) => {}
            Hit::Rewards => {
                let _ = self.session.apply(Command::ReviewRewards);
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
            // The card marked for removal stays marked: only Confirm removes it.
            Hit::Choice(i) if self.session.removal_selected() == Some(i) => self.cursor = i,
            Hit::Choice(i) => {
                self.cursor = i;
                self.activate_cursor();
            }
            Hit::PoolCard(i) => {
                if self.session.screen() == Screen::QuickPool {
                    self.cursor = i;
                    self.activate_cursor();
                }
            }
            Hit::PoolConfirm => {
                if self.session.screen() == Screen::QuickPool {
                    // Confirm is the entry after the cards.
                    self.cursor = self.session.run.quick_pool.len();
                    self.activate_cursor();
                }
            }
            Hit::Node(i) => {
                let room = self.session.available_nodes().get(i).copied();
                self.cursor = i;
                // With Confirm choices on, the first tap chooses the room and the second goes in.
                if self.session.options.confirm_cards()
                    && room.is_some()
                    && self.armed_room() != room
                {
                    self.map_armed = room.map(|r| (self.session.run.position, r));
                } else {
                    self.enter_cursor_node();
                }
            }
            Hit::MapGo => {
                if let Some(room) = self.armed_room()
                    && let Some(i) = self
                        .session
                        .available_nodes()
                        .iter()
                        .position(|&n| n == room)
                {
                    self.cursor = i;
                    self.enter_cursor_node();
                }
            }
        }
    }
}
