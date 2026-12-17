//! Application state and input handling. Keyboard and mouse both end up as
//! the same few operations, so everything is reachable either way.

use crate::combat_ui::CombatUi;
use crate::theme;
use gloam_core::map::NodeId;
use gloam_core::run::{Room, Run, RunError, REST_HEAL_PERCENT};
use gloam_core::seed::Seed;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use ratatui::style::Color;

/// What a screen region does when clicked or hovered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// A card in the combat hand.
    Card(usize),
    Enemy(usize),
    EndTurn,
    /// An entry in a menu list.
    Choice(usize),
    /// An available node on the map (index into `available_nodes`).
    Node(usize),
    /// Anywhere: used by the victory/defeat banner.
    Anywhere,
    /// The draw / discard / exhaust counts in combat.
    Piles,
    /// The deck count.
    Deck,
    /// "Unclaimed rewards" on the map.
    Rewards,
    /// The buttons of the quit confirmation.
    ConfirmYes,
    ConfirmNo,
}

/// What the viewer opened with `d` or `p` shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    /// Your whole deck.
    Deck,
    /// Draw, discard and exhaust piles (combat only).
    Piles,
}

#[derive(Clone, Copy, Debug)]
pub struct HitRegion {
    pub rect: Rect,
    pub hit: Hit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    GameOver,
    Combat,
    Ancient,
    Rewards,
    Rest,
    Shop,
    ActComplete,
    Map,
}

/// Choosing a card from the deck to remove.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    RestRemove,
    ShopRemoval,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Boon(usize),
    Gold,
    RewardCard(usize),
    SkipCards,
    RewardRelic,
    /// Close the rewards screen and return to the map; unclaimed rewards stay
    /// available until the next room is entered.
    Proceed,
    /// Reopen unclaimed rewards.
    ReviewRewards,
    RestHeal,
    RestRemove,
    ShopRemoval,
    Pick(usize),
    BackFromPick,
    BuyCard(usize),
    BuyRelic(usize),
    Leave,
    NextAct,
    Quit,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub choice: Choice,
    pub title: String,
    pub detail: String,
    pub price: Option<i32>,
    pub enabled: bool,
    pub color: Color,
}

impl Entry {
    fn new(choice: Choice, title: impl Into<String>, detail: impl Into<String>) -> Entry {
        Entry {
            choice,
            title: title.into(),
            detail: detail.into(),
            price: None,
            enabled: true,
            color: theme::TEXT,
        }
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
}

pub fn run_error_text(e: RunError) -> &'static str {
    match e {
        RunError::BoonPending => "Choose a boon first.",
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
    /// Whether the rewards screen is showing. Closing it (to look at the map)
    /// doesn't forfeit anything; that only happens on entering the next room.
    pub rewards_open: bool,
    pub notice: Option<String>,
    /// Asking whether to quit. Nothing else reacts while this is open.
    pub confirm_quit: bool,
    /// Which button of the quit dialog is highlighted (starts on No).
    pub confirm_yes: bool,
    /// Regions registered by the last draw, for mouse input.
    pub hits: Vec<HitRegion>,
    pub quit: bool,
}

impl App {
    pub fn new(seed: Seed) -> App {
        let mut app = App {
            run: Run::new(seed),
            combat: None,
            cursor: 0,
            picking: None,
            overlay: None,
            rewards_open: false,
            notice: None,
            confirm_quit: false,
            confirm_yes: false,
            hits: Vec::new(),
            quit: false,
        };
        app.sync();
        app
    }

    pub fn screen(&self) -> Screen {
        if self.run.dead && self.combat.is_none() {
            Screen::GameOver
        } else if self.combat.is_some() {
            Screen::Combat
        } else if !self.run.offers.is_empty() {
            Screen::Ancient
        } else if self.run.rewards.is_some() && self.rewards_open {
            Screen::Rewards
        } else {
            match self.run.room {
                Some(Room::Rest) => Screen::Rest,
                Some(Room::Shop(_)) => Screen::Shop,
                _ if self.run.act_complete => Screen::ActComplete,
                _ => Screen::Map,
            }
        }
    }

    /// Start a fight when the run is standing in a fight room.
    fn sync(&mut self) {
        if self.run.rewards.is_none() {
            self.rewards_open = false;
        }
        if self.combat.is_some() || self.run.dead || !self.run.offers.is_empty() {
            return;
        }
        if matches!(
            self.run.room,
            Some(Room::Fight) | Some(Room::Elite) | Some(Room::Boss)
        ) {
            if let Ok((combat, kind, enc)) = self.run.start_room_combat() {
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
            let mut v: Vec<Entry> = run
                .deck
                .iter()
                .enumerate()
                .map(|(i, id)| {
                    let def = id.def();
                    Entry::new(
                        Choice::Pick(i),
                        format!("{}  [{}]", def.name, def.cost),
                        def.description(),
                    )
                    .color(theme::kind_color(def.kind))
                })
                .collect();
            v.push(Entry::new(
                Choice::BackFromPick,
                "Back",
                "Choose something else.",
            ));
            return v;
        }
        match self.screen() {
            Screen::Ancient => run
                .offers
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    Entry::new(Choice::Boon(i), b.name(), b.description()).color(theme::ACCENT)
                })
                .collect(),
            Screen::Rewards => {
                let mut v = Vec::new();
                if let Some(rw) = &run.rewards {
                    if let Some(g) = rw.gold {
                        v.push(
                            Entry::new(Choice::Gold, format!("{g} gold"), "Take the gold.")
                                .color(theme::GOLD),
                        );
                    }
                    if let Some(cards) = &rw.cards {
                        for (i, id) in cards.iter().enumerate() {
                            let def = id.def();
                            v.push(
                                Entry::new(
                                    Choice::RewardCard(i),
                                    format!("{}  [{}]", def.name, def.cost),
                                    def.description(),
                                )
                                .color(theme::kind_color(def.kind)),
                            );
                        }
                        v.push(Entry::new(
                            Choice::SkipCards,
                            "Skip",
                            "Take none of these cards.",
                        ));
                    }
                    if let Some(r) = rw.relic {
                        v.push(
                            Entry::new(
                                Choice::RewardRelic,
                                format!("Relic: {}", r.name()),
                                r.description(),
                            )
                            .color(theme::ACCENT),
                        );
                    }
                }
                v.push(Entry::new(
                    Choice::Proceed,
                    "Continue to the map",
                    "Leave the rest for now. You can come back for it until you enter the next room.",
                ));
                v
            }
            Screen::Rest => {
                let heal = (run.max_hp * REST_HEAL_PERCENT / 100)
                    .max(1)
                    .min(run.max_hp - run.hp);
                vec![
                    Entry::new(
                        Choice::RestHeal,
                        "Rest",
                        format!("Heal {heal} HP ({} / {}).", run.hp, run.max_hp),
                    )
                    .color(theme::GOOD),
                    Entry::new(
                        Choice::RestRemove,
                        "Remove a card",
                        "Choose a card to remove from your deck.",
                    ),
                    Entry::new(Choice::Leave, "Leave", "Move on without doing anything."),
                ]
            }
            Screen::Shop => {
                let mut v = Vec::new();
                if let Some(Room::Shop(shop)) = &run.room {
                    for (i, it) in shop.cards.iter().enumerate() {
                        let def = it.item.def();
                        let title = if it.sold {
                            format!("SOLD  {}", def.name)
                        } else {
                            format!("{}  [{}]", def.name, def.cost)
                        };
                        v.push(
                            Entry::new(Choice::BuyCard(i), title, def.description())
                                .color(theme::kind_color(def.kind))
                                .price(it.price)
                                .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    for (i, it) in shop.relics.iter().enumerate() {
                        let title = if it.sold {
                            format!("SOLD  {}", it.item.name())
                        } else {
                            format!("Relic: {}", it.item.name())
                        };
                        v.push(
                            Entry::new(Choice::BuyRelic(i), title, it.item.description())
                                .color(theme::ACCENT)
                                .price(it.price)
                                .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    v.push(
                        Entry::new(
                            Choice::ShopRemoval,
                            "Remove a card",
                            "Pay to remove a card from your deck.",
                        )
                        .price(shop.removal_price)
                        .enabled(!shop.removal_used && run.gold >= shop.removal_price),
                    );
                }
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
            Screen::GameOver => vec![Entry::new(Choice::Quit, "Quit", "Leave the game.")],
            Screen::Combat | Screen::Map => Vec::new(),
        }
    }

    fn activate(&mut self, choice: Choice) {
        let result: Result<(), RunError> = match choice {
            Choice::Boon(i) => self.run.choose_boon(i),
            Choice::Gold => self.run.claim_gold(),
            Choice::RewardCard(i) => self.run.claim_card(i),
            Choice::SkipCards => self.run.skip_cards(),
            Choice::RewardRelic => self.run.claim_relic(),
            Choice::Proceed => {
                self.rewards_open = false;
                Ok(())
            }
            Choice::ReviewRewards => {
                self.rewards_open = self.run.rewards.is_some();
                Ok(())
            }
            Choice::RestHeal => self.run.rest_heal().map(|_| ()),
            Choice::RestRemove => {
                self.picking = Some(Pick::RestRemove);
                Ok(())
            }
            Choice::ShopRemoval => {
                self.picking = Some(Pick::ShopRemoval);
                Ok(())
            }
            Choice::Pick(i) => {
                let pick = self.picking.take();
                match pick {
                    Some(Pick::RestRemove) => self.run.rest_remove(i).map(|_| ()),
                    Some(Pick::ShopRemoval) => self.run.buy_removal(i).map(|_| ()),
                    None => Ok(()),
                }
            }
            Choice::BackFromPick => {
                self.picking = None;
                Ok(())
            }
            Choice::BuyCard(i) => self.run.buy_card(i),
            Choice::BuyRelic(i) => self.run.buy_relic(i),
            Choice::Leave => self.run.leave_room(),
            Choice::NextAct => {
                let r = self.run.next_act();
                self.rewards_open = false;
                r
            }
            Choice::Quit => {
                self.quit = true;
                Ok(())
            }
        };
        if let Err(e) = result {
            self.notice = Some(run_error_text(e).to_string());
        }
        // Buying keeps you in the shop and keeps your place in the list.
        if !matches!(choice, Choice::BuyCard(_) | Choice::BuyRelic(_)) {
            self.cursor = 0;
        }
        self.sync();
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
            Ok(_) => {
                self.rewards_open = false;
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
        match event {
            Event::Key(k) if k.kind == KeyEventKind::Press => self.on_key(*k),
            Event::Mouse(m) => self.on_mouse(*m),
            _ => {}
        }
        self.sync();
    }

    fn on_key(&mut self, key: KeyEvent) {
        self.notice = None;
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            // A second Ctrl-C while asking means yes.
            if self.confirm_quit {
                self.quit = true;
            } else {
                self.ask_to_quit();
            }
            return;
        }
        if self.confirm_quit {
            self.on_confirm_key(key.code);
            return;
        }
        if self.overlay.is_some() {
            if matches!(
                key.code,
                KeyCode::Esc
                    | KeyCode::Enter
                    | KeyCode::Char('d')
                    | KeyCode::Char('p')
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
            // d = your deck, p = this fight's piles. They are different things.
            KeyCode::Char('d') => {
                self.overlay = Some(Overlay::Deck);
                return;
            }
            KeyCode::Char('p') if self.combat.is_some() => {
                self.overlay = Some(Overlay::Piles);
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

    fn ask_to_quit(&mut self) {
        self.confirm_quit = true;
        self.confirm_yes = false;
        self.overlay = None;
    }

    fn on_confirm_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('y') | KeyCode::Char('Y') => self.quit = true,
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => self.confirm_quit = false,
            KeyCode::Left
            | KeyCode::Right
            | KeyCode::Tab
            | KeyCode::Char('h')
            | KeyCode::Char('l') => self.confirm_yes = !self.confirm_yes,
            KeyCode::Enter | KeyCode::Char(' ') => {
                if self.confirm_yes {
                    self.quit = true;
                } else {
                    self.confirm_quit = false;
                }
            }
            _ => {}
        }
    }

    fn on_menu_key(&mut self, code: KeyCode) {
        let len = self.entries().len();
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
            KeyCode::Esc if self.picking.take().is_some() => self.cursor = 0,
            // Esc on the rewards screen is the same as continuing to the map.
            KeyCode::Esc if self.screen() == Screen::Rewards => self.rewards_open = false,
            KeyCode::Char('r') if self.screen() == Screen::ActComplete => {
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
            // Go back for rewards you skipped.
            KeyCode::Char('r') => self.rewards_open = self.run.rewards.is_some(),
            _ => {}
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
        if self.confirm_quit {
            match m.kind {
                MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                    match self.hit_at(m.column, m.row) {
                        Some(Hit::ConfirmYes) => self.confirm_yes = true,
                        Some(Hit::ConfirmNo) => self.confirm_yes = false,
                        _ => {}
                    }
                }
                MouseEventKind::Down(MouseButton::Left) => match self.hit_at(m.column, m.row) {
                    Some(Hit::ConfirmYes) => self.quit = true,
                    // The No button, or anywhere outside the dialog.
                    _ => self.confirm_quit = false,
                },
                MouseEventKind::Down(MouseButton::Right) => self.confirm_quit = false,
                _ => {}
            }
            return;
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
                } else if self.picking.take().is_some() {
                    self.cursor = 0;
                }
            }
            MouseEventKind::ScrollUp => self.on_scroll(-1),
            MouseEventKind::ScrollDown => self.on_scroll(1),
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
                    if ui.targeting.is_some() {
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
        match self.hit_at(x, y) {
            Some(Hit::Card(i)) => {
                if let Some(ui) = self.combat.as_mut() {
                    if ui.targeting.is_none() && !ui.is_over() {
                        ui.select(i);
                    }
                }
            }
            Some(Hit::Enemy(i)) => {
                if let Some(ui) = self.combat.as_mut() {
                    if let Some(t) = ui.targeting.as_mut() {
                        if ui.combat.enemies.get(i).is_some_and(|e| e.is_alive()) {
                            t.cursor = i;
                        }
                    }
                }
            }
            Some(Hit::Choice(i)) | Some(Hit::Node(i)) => self.cursor = i,
            _ => {}
        }
    }

    fn on_click(&mut self, x: u16, y: u16) {
        let Some(hit) = self.hit_at(x, y) else {
            return;
        };
        match hit {
            Hit::Card(i) => {
                if let Some(ui) = self.combat.as_mut() {
                    if !ui.is_over() {
                        ui.play(i);
                    }
                }
            }
            Hit::Enemy(i) => {
                if let Some(ui) = self.combat.as_mut() {
                    ui.click_enemy(i);
                }
            }
            Hit::EndTurn => {
                if let Some(ui) = self.combat.as_mut() {
                    if !ui.is_over() {
                        ui.end_turn();
                    }
                }
            }
            Hit::Anywhere => self.finish_fight(),
            Hit::Piles => {
                if self.combat.is_some() {
                    self.overlay = Some(Overlay::Piles);
                }
            }
            Hit::Deck => self.overlay = Some(Overlay::Deck),
            Hit::Rewards => self.rewards_open = self.run.rewards.is_some(),
            Hit::ConfirmYes | Hit::ConfirmNo => {}
            Hit::Choice(i) => {
                self.cursor = i;
                self.activate_cursor();
            }
            Hit::Node(i) => {
                self.cursor = i;
                self.enter_cursor_node();
            }
        }
    }
}
