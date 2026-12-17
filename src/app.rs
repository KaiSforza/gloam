use crate::game::cards::starter_deck;
use crate::game::combat::Combat;
use crate::game::enemy::random_encounter;
use crate::game::map::{Map, NodeType};
use rand::Rng;
use rand::SeedableRng;
use rand::rngs::StdRng;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Wrap},
    Frame, Terminal,
};
use std::io;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Overlay {
    Deck,
    Map,
    Draw,
    Discard,
    Exhaust,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Map,
    Campfire,
    Combat,
    Reward,
    Victory,
    Defeat,
    Quit,
}

pub struct App {
    pub screen: Screen,
    pub selected_menu: usize,
    pub combat: Option<Combat>,
    pub map: Option<Map>,
    pub status: String,
    pub rng: StdRng,
    pub deck: Vec<Box<dyn crate::game::cards::Card>>,
    pub reward_cards: Vec<Box<dyn crate::game::cards::Card>>,
    pub selected_reward: usize,
    pub campfire_option: usize,
    pub campfire_card: usize,
    pub campfire_upgrading: bool,
    pub quit_confirm: bool,
    pub overlay: Option<Overlay>,
    pub overlay_scroll: usize,
    pub character: String,
    pub ascension: u8,
    pub gold: i32,
    pub potions: Vec<Option<String>>,
    pub floor_type: char,
    pub current_floor: usize,
    pub total_floors: usize,
    pub boss: String,
    pub player_hp: i32,
    pub player_max_hp: i32,
    pub debug: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Menu,
            selected_menu: 0,
            combat: None,
            map: None,
            status: String::from("Welcome to sts_tui"),
            quit_confirm: false,
            overlay: None,
            overlay_scroll: 0,
            rng: StdRng::seed_from_u64(42),
            deck: if std::env::var("STS_DEBUG").ok().as_deref() == Some("1") {
                crate::game::cards::debug_deck()
            } else {
                starter_deck()
            },
            reward_cards: Vec::new(),
            selected_reward: 0,
            campfire_option: 0,
            campfire_card: 0,
            campfire_upgrading: false,
            character: "Ironclad".into(),
            ascension: 0,
            gold: 99,
            potions: vec![None, None, None],
            floor_type: 'e',
            current_floor: 1,
            total_floors: 15,
            boss: "Boss".into(),
            player_hp: 80,
            player_max_hp: 80,
            debug: std::env::var("STS_DEBUG").ok().as_deref() == Some("1"),
        }
    }

    pub fn run<B>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()>
    where
        B: Backend<Error = io::Error>,
    {
        loop {
            terminal.draw(|f| self.render(f))?;
            if self.screen == Screen::Quit {
                break;
            }
            if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                self.handle_key(key);
            }
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if self.quit_confirm {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                    self.screen = Screen::Quit;
                }
                _ => {
                    self.quit_confirm = false;
                }
            }
            return;
        }
        // Overlay popups, layered on top of the current screen.
        if self.overlay.is_some() {
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Backspace => {
                    self.overlay = None;
                    self.overlay_scroll = 0;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.overlay_scroll = self.overlay_scroll.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.overlay_scroll = self.overlay_scroll.saturating_add(1);
                }
                _ => {}
            }
            return;
        }

        // Global view keybinds.
        match key.code {
            KeyCode::Char('m') | KeyCode::Char('M') => {
                if self.map.is_some() {
                    self.overlay = Some(Overlay::Map);
                    self.overlay_scroll = 0;
                    return;
                }
            }
            KeyCode::Char('d') | KeyCode::Char('D') => {
                self.overlay = Some(Overlay::Deck);
                self.overlay_scroll = 0;
                return;
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                if self.combat.is_some() {
                    self.overlay = Some(Overlay::Draw);
                    self.overlay_scroll = 0;
                    return;
                }
            }
            KeyCode::Char('s') | KeyCode::Char('S') => {
                if self.combat.is_some() {
                    self.overlay = Some(Overlay::Discard);
                    self.overlay_scroll = 0;
                    return;
                }
            }
            KeyCode::Char('f') | KeyCode::Char('F') => {
                if self.combat.is_some() {
                    self.overlay = Some(Overlay::Exhaust);
                    self.overlay_scroll = 0;
                    return;
                }
            }
            _ => {}
        }

        if self.screen == Screen::Menu {
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    self.selected_menu = self.selected_menu.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.selected_menu = (self.selected_menu + 1).min(1);
                }
                KeyCode::Enter | KeyCode::Char(' ') => match self.selected_menu {
                    0 => {
                        self.rng = StdRng::seed_from_u64(42);
                        self.deck = if self.debug {
                            crate::game::cards::debug_deck()
                        } else {
                            starter_deck()
                        };
                        self.player_hp = 80;
                        self.player_max_hp = 80;
                        let m = Map::new(&mut self.rng);
                        self.total_floors = m.floors.len();
                        self.current_floor = 1;
                        self.floor_type = 'e';
                        self.map = Some(m);
                        self.screen = Screen::Map;
                        self.status = "Started run".into();
                    }
                    _ => self.screen = Screen::Quit,
                },
                KeyCode::Char('q') | KeyCode::Esc => {
                    self.quit_confirm = true;
                }
                _ => {}
            }
            return;
        }

        if self.screen == Screen::Map {
            if let Some(m) = self.map.as_mut() {
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => m.move_selection(-1),
                    KeyCode::Down | KeyCode::Char('j') => m.move_selection(1),
                    KeyCode::Left | KeyCode::Char('h') => m.move_selection(-1),
                    KeyCode::Right | KeyCode::Char('l') => m.move_selection(1),
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        let node = m.choose(&mut self.rng);
                        self.floor_type = self.floor_type_char(node);
                        if let Some(mm) = self.map.as_ref() {
                            self.current_floor = mm.layer;
                        }
                        match node {
                            NodeType::Combat | NodeType::Elite | NodeType::Boss => {
                                let enemies = random_encounter(node, &mut self.rng);
                                let seed = self.rng.r#gen();
                                self.combat = Some(Combat::new(
                                    enemies,
                                    self.deck.clone(),
                                    self.player_hp,
                                    self.player_max_hp,
                                    seed,
                                ));
                                if self.debug {
                                    if let Some(c) = self.combat.as_mut() {
                                        c.draw_cards(5);
                                        for enemy in &mut c.enemies {
                                            enemy.hp = 1;
                                            enemy.max_hp = 1;
                                        }
                                    }
                                }
                                self.screen = Screen::Combat;
                            }
                            NodeType::Rest => {
                                self.campfire_option = 0;
                                self.campfire_card = 0;
                                self.campfire_upgrading = false;
                                self.status = "Campfire".into();
                                self.screen = Screen::Campfire;
                            }
                            _ => {
                                self.status = format!("{} (placeholder)", node.label());
                                if let Some(mm) = self.map.as_ref() {
                                    if mm.is_finished() {
                                        self.screen = Screen::Victory;
                                    }
                                }
                            }
                        }
                    }
                    KeyCode::Char('q') | KeyCode::Esc => {
                    self.quit_confirm = true;
                }
                    _ => {}
                }
            }
            return;
        }

        if self.screen == Screen::Campfire {
            if self.campfire_upgrading {
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => {
                        self.campfire_card = self.campfire_card.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        if !self.deck.is_empty() {
                            self.campfire_card =
                                (self.campfire_card + 1).min(self.deck.len().saturating_sub(1));
                        }
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        if let Some(card) = self.deck.get_mut(self.campfire_card) {
                            card.upgrade();
                            self.status = format!("Upgraded {}", card.name());
                        }
                        self.campfire_upgrading = false;
                        self.screen = Screen::Map;
                        if let Some(mm) = self.map.as_ref() {
                            if mm.is_finished() {
                                self.screen = Screen::Victory;
                            }
                        }
                    }
                    KeyCode::Esc => {
                        self.campfire_upgrading = false;
                    }
                    KeyCode::Char('q') => {
                        self.quit_confirm = true;
                    }
                    _ => {}
                }
            } else {
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => {
                        self.campfire_option = self.campfire_option.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        self.campfire_option = (self.campfire_option + 1).min(1);
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        match self.campfire_option {
                            0 => {
                                let heal = (self.player_max_hp as f32 * 0.2).round() as i32;
                                self.player_hp = (self.player_hp + heal).min(self.player_max_hp);
                                self.status = format!("Healed {} HP", heal);
                                self.screen = Screen::Map;
                                if let Some(mm) = self.map.as_ref() {
                                    if mm.is_finished() {
                                        self.screen = Screen::Victory;
                                    }
                                }
                            }
                            _ => {
                                if !self.deck.is_empty() {
                                    self.campfire_upgrading = true;
                                    self.campfire_card = 0;
                                } else {
                                    self.status = "No cards to upgrade".into();
                                    self.screen = Screen::Map;
                                }
                            }
                        }
                    }
                    KeyCode::Esc => {
                        self.screen = Screen::Map;
                    }
                    KeyCode::Char('q') => {
                        self.quit_confirm = true;
                    }
                    _ => {}
                }
            }
            return;
        }

        if self.screen == Screen::Reward {
            match key.code {
                KeyCode::Left | KeyCode::Char('h') | KeyCode::Up | KeyCode::Char('k') => {
                    self.selected_reward = self.selected_reward.saturating_sub(1);
                }
                KeyCode::Right | KeyCode::Char('l') | KeyCode::Down | KeyCode::Char('j') => {
                    if !self.reward_cards.is_empty() {
                        self.selected_reward = (self.selected_reward + 1)
                            .min(self.reward_cards.len().saturating_sub(1));
                    }
                }
                KeyCode::Enter | KeyCode::Char(' ') => {
                    if let Some(card) = self.reward_cards.get(self.selected_reward) {
                        self.deck.push(card.clone());
                    }
                    self.reward_cards.clear();
                    self.screen = Screen::Map;
                }
                KeyCode::Char('s') => {
                    self.reward_cards.clear();
                    self.screen = Screen::Map;
                }
                KeyCode::Char('q') => {
                    self.quit_confirm = true;
                }
                KeyCode::Esc => {
                    self.quit_confirm = true;
                }
                _ => {}
            }
            return;
        }

        if self.screen == Screen::Combat {
            if let Some(c) = self.combat.as_mut() {
                match key.code {
                    KeyCode::Left | KeyCode::Char('h') => {
                        if c.pending_card.is_some() {
                            let alive = c.alive_enemies();
                            if !alive.is_empty() {
                                let pos = alive.iter().position(|&i| i == c.target).unwrap_or(0);
                                let prev = if pos == 0 { alive.len() - 1 } else { pos - 1 };
                                c.target = alive[prev];
                            }
                        } else if !c.hand.is_empty() {
                            c.selected_hand = c.selected_hand.saturating_sub(1);
                        }
                    }
                    KeyCode::Right | KeyCode::Char('l') => {
                        if c.pending_card.is_some() {
                            let alive = c.alive_enemies();
                            if !alive.is_empty() {
                                let pos = alive.iter().position(|&i| i == c.target).unwrap_or(0);
                                let next = (pos + 1) % alive.len();
                                c.target = alive[next];
                            }
                        } else if !c.hand.is_empty() {
                            c.selected_hand = (c.selected_hand + 1).min(c.hand.len().saturating_sub(1));
                        }
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        if c.pending_card.is_some() {
                            let alive = c.alive_enemies();
                            if !alive.is_empty() {
                                let pos = alive.iter().position(|&i| i == c.target).unwrap_or(0);
                                let prev = if pos == 0 { alive.len() - 1 } else { pos - 1 };
                                c.target = alive[prev];
                            }
                        } else if !c.hand.is_empty() {
                            c.selected_hand = c.selected_hand.saturating_sub(1);
                        }
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        if c.pending_card.is_some() {
                            let alive = c.alive_enemies();
                            if !alive.is_empty() {
                                let pos = alive.iter().position(|&i| i == c.target).unwrap_or(0);
                                let next = (pos + 1) % alive.len();
                                c.target = alive[next];
                            }
                        } else if !c.hand.is_empty() {
                            c.selected_hand =
                                (c.selected_hand + 1).min(c.hand.len().saturating_sub(1));
                        }
                    }
                    KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('p') => {
                        if c.pending_card.is_some() {
                            let _ = c.confirm_pending();
                        } else {
                            let idx = c.selected_hand;
                            let _ = c.begin_play_card(idx);
                        }
                        c.clamp_target();
                    }
                    KeyCode::Char('e') => {
                        c.end_turn();
                    }
                    KeyCode::Char('[') => {
                        c.log_scroll = c.log_scroll.saturating_add(1);
                    }
                    KeyCode::Char(']') => {
                        c.log_scroll = c.log_scroll.saturating_sub(1);
                    }
                    KeyCode::Char('i') => {
                        let alive = c.alive_enemies();
                        if !alive.is_empty() {
                            let pos = alive.iter().position(|&x| x == c.target).unwrap_or(0);
                            let prev = if pos == 0 { alive.len() - 1 } else { pos - 1 };
                            c.target = alive[prev];
                        }
                    }
                    KeyCode::Char('o') => {
                        let alive = c.alive_enemies();
                        if !alive.is_empty() {
                            let pos = alive.iter().position(|&x| x == c.target).unwrap_or(0);
                            let next = (pos + 1) % alive.len();
                            c.target = alive[next];
                        }
                    }
                    KeyCode::Char('q') => {
                        self.quit_confirm = true;
                    }
                    KeyCode::Esc => {
                        if let Some(c) = self.combat.as_mut() {
                            if c.pending_card.is_some() {
                                c.cancel_pending();
                            } else {
                                self.quit_confirm = true;
                            }
                        }
                    }
                    _ => {}
                }
            }
            let victory = self.combat.as_ref().map(|c| c.victory).unwrap_or(false);
            let defeat = self.combat.as_ref().map(|c| c.defeat).unwrap_or(false);
            if victory {
                if let Some(c) = self.combat.as_ref() {
                    self.player_hp = c.player_hp;
                    let mut collected = Vec::new();
                    collected.extend(c.hand.clone());
                    collected.extend(c.draw.clone());
                    collected.extend(c.discard.clone());
                    collected.extend(c.exhaust.clone());
                    self.deck = collected;
                }
                self.combat = None;
                if let Some(m) = self.map.as_ref() {
                    if m.is_finished() {
                        self.screen = Screen::Victory;
                    } else {
                        self.reward_cards = crate::game::cards::reward_choices(&mut self.rng);
                        self.selected_reward = 0;
                        self.screen = Screen::Reward;
                    }
                } else {
                    self.screen = Screen::Victory;
                }
            }
            if defeat {
                self.screen = Screen::Defeat;
            }
            return;
        }

        // victory/defeat
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc | KeyCode::Enter | KeyCode::Char(' ') => {
                self.screen = Screen::Menu;
                self.combat = None;
            }
            _ => {}
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        match self.screen {
            Screen::Menu => self.render_menu(frame),
            Screen::Map => self.render_map(frame),
            Screen::Campfire => self.render_campfire(frame),
            Screen::Reward => self.render_reward(frame),
            Screen::Combat => self.render_combat(frame),
            Screen::Victory => self.render_end(frame, "Victory!", Color::Green),
            Screen::Defeat => self.render_end(frame, "Defeat", Color::Red),
            Screen::Quit => {}
        }
        if self.overlay.is_some() {
            self.render_overlay(frame);
        }
    }

    fn render_overlay(&self, frame: &mut Frame) {
        let (title, items): (&str, Vec<String>) = match self.overlay {
            Some(Overlay::Deck) => (
                "Deck",
                self.deck.iter().map(|c| format!("{} (cost {}) {}", c.name(), c.cost(), if c.upgraded() { "+" } else { "" })).collect(),
            ),
            Some(Overlay::Map) => {
                let lines: Vec<String> = if let Some(m) = self.map.as_ref() {
                    m.floors.iter().enumerate().map(|(i, floor)| {
                        format!(
                            "Floor {:>2}: {}",
                            i,
                            floor.iter().map(|n| n.node_type.letter().to_string()).collect::<Vec<_>>().join(" ")
                        )
                    }).collect()
                } else {
                    vec!["No map".into()]
                };
                ("Map", lines)
            }
            Some(Overlay::Draw) => (
                "Draw Pile",
                self.combat.as_ref().map(|c| c.draw.iter().map(|card| card.name().to_string()).collect()).unwrap_or_default(),
            ),
            Some(Overlay::Discard) => (
                "Discard Pile",
                self.combat.as_ref().map(|c| c.discard.iter().map(|card| card.name().to_string()).collect()).unwrap_or_default(),
            ),
            Some(Overlay::Exhaust) => (
                "Exhaust Pile",
                self.combat.as_ref().map(|c| c.exhaust.iter().map(|card| card.name().to_string()).collect()).unwrap_or_default(),
            ),
            None => ("", Vec::new()),
        };

        let area = frame.area();
        let width = area.width.saturating_sub(8).min(70).max(20);
        let height = area.height.saturating_sub(4).min(22).max(8);
        let x = (area.width.saturating_sub(width)) / 2;
        let y = (area.height.saturating_sub(height)) / 2;
        let rect = ratatui::layout::Rect { x, y, width, height };

        let mut text = String::new();
        text.push_str(&format!("{}  ({} cards)\n", title, items.len()));
        text.push_str("-----------------------------\n");
        let scroll = self.overlay_scroll.min(items.len().saturating_sub(1));
        for item in items.iter().skip(scroll).take(height as usize - 4) {
            text.push_str(item);
            text.push('\n');
        }
        if items.is_empty() {
            text.push_str("(empty)\n");
        }
        let popup = Paragraph::new(text)
            .block(Block::default().title(title).borders(Borders::ALL).border_type(BorderType::Rounded))
            .style(Style::default().bg(Color::Black));
        frame.render_widget(ratatui::widgets::Clear, rect);
        frame.render_widget(popup, rect);
    }
    fn render_menu(&self, frame: &mut Frame) {
        let area = frame.area();
        let block = Block::default()
            .title("Slay the Spire (terminal)")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded);
        let lines = vec![
            Line::from(self.status.as_str()),
            Line::from(""),
            Line::from(if self.selected_menu == 0 {
                "> Start combat"
            } else {
                "  Start combat"
            })
            .style(if self.selected_menu == 0 {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            }),
            Line::from(if self.selected_menu == 1 {
                "> Quit"
            } else {
                "  Quit"
            })
            .style(if self.selected_menu == 1 {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            }),
            Line::from(""),
            Line::from("j/k or arrows move, Enter select, q/Esc quit")
                .style(Style::default().fg(Color::DarkGray)),
        ];
        let p = Paragraph::new(lines)
            .alignment(ratatui::layout::Alignment::Center)
            .block(block);
        frame.render_widget(p, area);
    }
    fn render_map(&mut self, frame: &mut Frame) {
        let selected_ft = self
            .map
            .as_ref()
            .and_then(|m| m.current_options().get(m.selected).copied())
            .map(|n| match n {
                crate::game::map::NodeType::Combat => 'e',
                crate::game::map::NodeType::Elite => 'E',
                crate::game::map::NodeType::Rest => 'r',
                crate::game::map::NodeType::Event => '?',
                crate::game::map::NodeType::Shop => '$',
                crate::game::map::NodeType::Treasure => 't',
                crate::game::map::NodeType::Boss => 'B',
                crate::game::map::NodeType::Ancient => 'A',
                crate::game::map::NodeType::Unknown => '?',
            });
        let top_text = self.top_bar_text(selected_ft, None);
        let Some(m) = self.map.as_ref() else {
            return;
        };
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Min(0), Constraint::Length(3)])
            .split(area);
        let top = Paragraph::new(top_text);
        frame.render_widget(top, chunks[0]);

        let floors = &m.floors;
        let edges = &m.edges;
        let max_lane = 6usize;
        let rows = max_lane * 2 + 1;
        let floor_spacing = 3usize;
        let cols = if floors.is_empty() {
            1
        } else {
            1 + (floors.len() - 1) * floor_spacing
        };
        let mut chars = vec![vec![' '; cols]; rows];
        let mut colors = vec![vec![Color::DarkGray; cols]; rows];

        for (i, floor) in floors.iter().enumerate() {
            for (idx, node) in floor.iter().enumerate() {
                let row = node.lane * 2;
                let col = i * floor_spacing;
                let display_char = if !node.revealed && node.node_type == NodeType::Unknown {
                    '?'
                } else {
                    node.node_type.letter()
                };
                let is_available = m.layer == i && m.available.contains(&idx);
                let is_selected = m.layer == i && m.available.get(m.selected).copied() == Some(idx);
                let color = if node.visited {
                    Color::White
                } else if is_selected {
                    Color::Green
                } else if is_available {
                    Color::Yellow
                } else {
                    Color::DarkGray
                };
                chars[row][col] = display_char;
                colors[row][col] = color;
            }
        }

        // Build edges with box-drawing characters and junctions.
        let mut masks = vec![vec![0u8; cols]; rows];
        for i in 0..floors.len().saturating_sub(1) {
            if let Some(edge_list) = edges.get(i) {
                for (p_idx, c_idx) in edge_list {
                    let pnode = floors.get(i).and_then(|f| f.get(*p_idx));
                    let cnode = floors.get(i + 1).and_then(|f| f.get(*c_idx));
                    if let (Some(pnode), Some(cnode)) = (pnode, cnode) {
                        let spine = i * floor_spacing + 1;
                        let r1 = pnode.lane * 2;
                        let r2 = cnode.lane * 2;
                        if r1 == r2 {
                            masks[r1][spine] |= 4 | 8;
                        } else if r1 < r2 {
                            masks[r1][spine] |= 4 | 2;
                            masks[r2][spine] |= 8 | 1;
                            for r in (r1 + 1)..r2 {
                                masks[r][spine] |= 1 | 2;
                            }
                        } else {
                            masks[r1][spine] |= 4 | 1;
                            masks[r2][spine] |= 8 | 2;
                            for r in (r2 + 1)..r1 {
                                masks[r][spine] |= 1 | 2;
                            }
                        }
                        let extra_rows = if r1 == r2 { [r1, r2] } else { [r2, r2] };
                        for extra in (i * floor_spacing + 2)..((i + 1) * floor_spacing) {
                            for &rr in &extra_rows {
                                masks[rr][extra] |= 4 | 8;
                            }
                        }                    }
                }
            }
        }
        for r in 0..rows {
            for col in 0..cols {
                let bits = masks[r][col];
                if bits == 0 {
                    continue;
                }
                let ch = match bits {
                    1 | 2 | 3 => '│',
                    4 | 8 | 12 => '─',
                    5 => '┘',
                    6 => '┐',
                    9 => '└',
                    10 => '┌',
                    14 => '┬',
                    13 => '┴',
                    7 => '┤',
                    11 => '├',
                    _ => '┼',
                };
                chars[r][col] = ch;
                colors[r][col] = Color::DarkGray;
            }
        }
        // Trim only trailing blank cells so the map hugs its content.
        let mut lines: Vec<Line> = (0..rows)
            .map(|row| {
                let last = chars[row]
                    .iter()
                    .rposition(|&c| c != ' ')
                    .map(|i| i + 1)
                    .unwrap_or(0);
                let mut spans: Vec<Span> = Vec::with_capacity(last);
                for col in 0..last {
                    let ch = chars[row][col];
                    let color = colors[row][col];
                    if ch == ' ' {
                        spans.push(Span::raw(" "));
                    } else {
                        spans.push(Span::styled(ch.to_string(), Style::default().fg(color)));
                    }
                }
                Line::from(spans)
            })
            .filter(|line| !line.spans.iter().all(|s| s.content.trim().is_empty()))
            .collect();
        lines.push(Line::from(""));

        let sel_text = m
            .available
            .get(m.selected)
            .and_then(|&idx| {
                m.floors
                    .get(m.layer)
                    .and_then(|f| f.get(idx))
                    .map(|n| format!("Selected: {}  (j/k move, Enter choose)", n.node_type.letter()))
            })
            .unwrap_or_else(|| String::from("Selected: none"));
        lines.push(Line::from(sel_text).style(Style::default().fg(Color::Yellow)));

        lines.push(
            Line::from("j/k select node, Enter choose, q quit")
                .style(Style::default().fg(Color::DarkGray)),
        );
        let block = Block::default().title("Map").borders(Borders::ALL);
        let p = Paragraph::new(lines).block(block);
        frame.render_widget(p, chunks[1]);

        let help_text = if self.quit_confirm {
            "Quit? press y or Enter to confirm; any other key cancels"
        } else {
            "j/k choose node, Enter select, q quit"
        };
        let help = Paragraph::new(Line::from(help_text))
            .style(Style::default().fg(Color::DarkGray))
            .block(Block::default().borders(Borders::ALL).title("Controls"));
        frame.render_widget(help, chunks[2]);
    }

    fn colorize_log(line: &str) -> ratatui::text::Line<'static> {
        let lower = line.to_lowercase();
        let color = if lower.contains("turn") {
            Color::Cyan
        } else if lower.contains("damage") {
            Color::Red
        } else if lower.contains("block") {
            Color::Blue
        } else if lower.contains("strength") || lower.contains("vulnerable") {
            Color::Green
        } else if lower.contains("weak") || lower.contains("poison") {
            Color::Yellow
        } else {
            Color::White
        };
        ratatui::text::Line::from(ratatui::text::Span::styled(
            line.to_string(),
            Style::default().fg(color),
        ))
    }

    fn floor_type_char(&self, node: crate::game::map::NodeType) -> char {
        match node {
            crate::game::map::NodeType::Combat => 'e',
            crate::game::map::NodeType::Elite => 'E',
            crate::game::map::NodeType::Rest => 'r',
            crate::game::map::NodeType::Event => '?',
            crate::game::map::NodeType::Shop => '$',
            crate::game::map::NodeType::Treasure => 'c',
            crate::game::map::NodeType::Boss => 'B',
            crate::game::map::NodeType::Ancient => 'A',
            crate::game::map::NodeType::Unknown => '?',
        }
    }

    fn top_bar_text(&self, floor_type_override: Option<char>, hp_override: Option<(i32, i32)>) -> String {
        let ft = floor_type_override.unwrap_or(self.floor_type);
        let (hp, maxhp) = hp_override.unwrap_or((self.player_hp, self.player_max_hp));
        let potions: Vec<String> = self
            .potions
            .iter()
            .map(|p| {
                if p.is_some() {
                    "[p]".to_string()
                } else {
                    "[ ]".to_string()
                }
            })
            .collect();
        format!(
            "{} A{}   HP {}/{}   g. {}   {}   {} {}/{}   Boss: {}",
            self.character,
            self.ascension,
            hp,
            maxhp,
            self.gold,
            potions.join(" "),
            ft,
            self.current_floor,
            self.total_floors,
            self.boss
        )
    }

    fn render_campfire(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Min(0), Constraint::Length(3)])
            .split(area);
        let top = Paragraph::new(self.top_bar_text(None, None));
        frame.render_widget(top, chunks[0]);

        let block = Block::default().title("Campfire").borders(Borders::ALL);
        let mut lines = Vec::new();
        if self.campfire_upgrading {
            lines.push(Line::from("Choose a card to upgrade (Enter) or Esc to cancel").style(Style::default().fg(Color::Yellow)));
            lines.push(Line::from(""));
            for (i, card) in self.deck.iter().enumerate() {
                let sel = if i == self.campfire_card { ">" } else { " " };
                let upgraded = if card.upgraded() { "+" } else { " " };
                lines.push(Line::from(format!(
                    "{} {} {} (cost {})",
                    sel,
                    upgraded,
                    card.name(),
                    card.cost()
                )));
            }
        } else {
            lines.push(Line::from("Choose an option:").style(Style::default().fg(Color::Yellow)));
            lines.push(Line::from(""));
            let opts = ["Heal 20% of max HP", "Upgrade a card"];
            for (i, text) in opts.iter().enumerate() {
                let sel = if i == self.campfire_option { ">" } else { " " };
                lines.push(Line::from(format!("{} {}", sel, text)));
            }
        }
        let p = Paragraph::new(lines).block(block);
        frame.render_widget(p, chunks[1]);

        let help = Paragraph::new(if self.campfire_upgrading {
            "j/k select card, Enter upgrade, Esc cancel, q quit"
        } else {
            "j/k select option, Enter confirm, Esc cancel, q quit"
        })
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::ALL).title("Controls"));
        frame.render_widget(help, chunks[2]);
    }
    fn render_reward(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let block = Block::default()
            .title("Choose a card reward")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded);
        let mut lines = Vec::new();
        if self.reward_cards.is_empty() {
            lines.push(Line::from("No reward cards."));
        } else {
            for (i, card) in self.reward_cards.iter().enumerate() {
                let sel = if i == self.selected_reward { ">" } else { " " };
                lines.push(Line::from(format!(
                    "{} [{}] {} - {}",
                    sel,
                    card.cost(),
                    card.name(),
                    card.description()
                )));
            }
        }
        lines.push(Line::from(""));
        lines.push(Line::from("Enter pick  s skip  q quit").style(Style::default().fg(Color::DarkGray)));
        let p = Paragraph::new(lines).block(block);
        frame.render_widget(p, area);
    }

    fn render_combat(&mut self, frame: &mut Frame) {
        let hp = self
            .combat
            .as_ref()
            .map(|c| (c.player_hp, c.player_max_hp))
            .unwrap_or((self.player_hp, self.player_max_hp));
        let top_text = self.top_bar_text(None, Some(hp));
        let Some(c) = self.combat.as_mut() else {
            return;
        };
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(6),
                Constraint::Length(1),
                Constraint::Length(7),
                Constraint::Length(3),
                Constraint::Length(5),
            ])
            .split(area);

        // top bar
        let top = Paragraph::new(top_text);
        frame.render_widget(top, chunks[0]);

        // battle area
        let battle_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(28), Constraint::Length(2), Constraint::Min(20)])
            .split(chunks[1]);

        // enemies (side by side)
        if c.enemies.is_empty() {
            let b = Block::default().title("Enemies").borders(Borders::ALL);
            frame.render_widget(b, battle_chunks[2]);
        } else {
            let n = c.enemies.len();
            let constraints: Vec<Constraint> = (0..n).map(|_| Constraint::Ratio(1, n as u32)).collect();
            let enemy_slots = Layout::default()
                .direction(Direction::Horizontal)
                .constraints(constraints)
                .split(battle_chunks[2]);
            for (i, e) in c.enemies.iter().enumerate() {
                let sel = if i == c.target { ">" } else { " " };
                let block_s = if e.block > 0 {
                    format!("Block {}", e.block)
                } else {
                    String::new()
                };
                let intent = match &e.intent {
                    crate::game::enemy::Intent::Attack(n) => format!("Attack {}", n),
                    crate::game::enemy::Intent::Defend(n) => format!("Defend {}", n),
                    crate::game::enemy::Intent::Buff(s) => format!("Buff {}", s),
                    crate::game::enemy::Intent::Debuff(s) => format!("Debuff {}", s),
                    crate::game::enemy::Intent::Unknown => "?".into(),
                };
                let mut lines = vec![Line::from(format!("HP {}/{}", e.hp, e.max_hp))];
                if e.block > 0 {
                    lines.push(Line::from(Span::styled(
                        "████████".to_string(),
                        Style::default().fg(Color::Blue),
                    )));
                } else {
                    let filled = if e.max_hp > 0 {
                        ((e.hp as f32 / e.max_hp as f32) * 8.0).round() as usize
                    } else {
                        0
                    }
                    .min(8);
                    lines.push(Line::from(Span::styled(
                        format!("{}{}", "█".repeat(filled), "░".repeat(8 - filled)),
                        Style::default().fg(Color::Red),
                    )));
                }
                if !block_s.is_empty() {
                    lines.push(Line::from(block_s));
                }
                lines.push(Line::from(format!("Intent: {}", intent)));
                let s = e.powers.get(crate::game::powers::Power::Strength);
                let v = e.powers.get(crate::game::powers::Power::Vulnerable);
                let w = e.powers.get(crate::game::powers::Power::Weak);
                let p = e.powers.get(crate::game::powers::Power::Poison);
                if s != 0 {
                    lines.push(Line::from(format!("Str {}", s)));
                }
                if v > 0 {
                    lines.push(Line::from(format!("Vuln {}", v)));
                }
                if w > 0 {
                    lines.push(Line::from(format!("Weak {}", w)));
                }
                if p > 0 {
                    lines.push(Line::from(format!("Pois {}", p)));
                }
                let style = if e.is_dead() {
                    Style::default().fg(Color::DarkGray)
                } else if i == c.target {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                };
                let eb = Block::default()
                    .title(format!("{} {}", sel, e.name))
                    .borders(Borders::ALL)
                    .border_style(style);
                frame.render_widget(Paragraph::new(lines).block(eb), enemy_slots[i]);
            }
        }

        // player
        let mut player_lines = vec![Line::from(format!(
            "Player HP {}/{}  Block {}",
            c.player_hp, c.player_max_hp, c.player_block
        ))];
        let strength = c
            .player_powers
            .get(crate::game::powers::Power::Strength);
        if strength != 0 {
            player_lines.push(Line::from(format!("Strength {}", strength)));
        }
        let vulnerable = c
            .player_powers
            .get(crate::game::powers::Power::Vulnerable);
        if vulnerable > 0 {
            player_lines.push(Line::from(format!("Vulnerable {}", vulnerable)));
        }
        let weak = c.player_powers.get(crate::game::powers::Power::Weak);
        if weak > 0 {
            player_lines.push(Line::from(format!("Weak {}", weak)));
        }
        let poison = c.player_powers.get(crate::game::powers::Power::Poison);
        if poison > 0 {
            player_lines.push(Line::from(format!("Poison {}", poison)));
        }
        player_lines.push(Line::from(format!("Draw {}  Discard {}", c.draw.len(), c.discard.len())));
        let mut lines = player_lines;
        if c.player_block > 0 {
            lines.insert(
                1,
                Line::from(Span::styled(
                    "████████████".to_string(),
                    Style::default().fg(Color::Blue),
                )),
            );
        } else {
            let pfill = if c.player_max_hp > 0 {
                ((c.player_hp as f32 / c.player_max_hp as f32) * 12.0).round() as usize
            } else {
                0
            }
            .min(12);
            lines.insert(
                1,
                Line::from(Span::styled(
                    format!("{}{}", "█".repeat(pfill), "░".repeat(12 - pfill)),
                    Style::default().fg(Color::Red),
                )),
            );
        }
        if let Some(idx) = c.pending_card {
            if let Some(card) = c.hand.get(idx) {
                lines.push(Line::from(format!(
                    "Targeting: {}  (choose enemy, Enter confirm, Esc cancel)",
                    card.name()
                )));
            }
        }
        // log lives in its own window below the cards now
        let player_block = Block::default().title("Player").borders(Borders::ALL);
        let player_p = Paragraph::new(lines).block(player_block).wrap(Wrap { trim: true });
        frame.render_widget(player_p, battle_chunks[0]);

        // energy bar
        let display_max = c.player_max_energy.clamp(0, 5) as usize;
        let overflow = c.player_max_energy > 5;
        let pending_cost = c
            .pending_card
            .and_then(|idx| c.hand.get(idx))
            .map(|card| card.cost() as usize)
            .unwrap_or(0);
        let mut spans = vec![Span::raw(format!("{}/{} ", c.player_energy, c.player_max_energy))];
        for i in 0..display_max {
            let available = (i as i32) < c.player_energy;
            let highlighted = available && i < pending_cost;
            let ch = if available { "█" } else { "░" };
            let color = if highlighted {
                Color::Yellow
            } else if available {
                Color::Cyan
            } else {
                Color::DarkGray
            };
            let style = Style::default().fg(color);
            let style = if highlighted {
                style.add_modifier(Modifier::BOLD)
            } else {
                style
            };
            spans.push(Span::styled(format!("{} ", ch), style));
        }
        if overflow {
            spans.push(Span::raw("..."));
        }
        // trim trailing space in the rendered string by leaving as-is (minor)
        let energy_line = Line::from(spans);
        frame.render_widget(Paragraph::new(energy_line), chunks[2]);

        // hand
        let hand_area = chunks[3];
        let hand_block = Block::default().title("Hand").borders(Borders::ALL);
        frame.render_widget(hand_block.clone(), hand_area);
        let inner = hand_block.inner(hand_area);
        if c.hand.is_empty() {
            let p = Paragraph::new(" (empty hand)");
            frame.render_widget(p, inner);
        } else {
            let n = c.hand.len();
            let constraints: Vec<Constraint> = (0..n).map(|_| Constraint::Ratio(1, n as u32)).collect();
            let slots = Layout::default()
                .direction(Direction::Horizontal)
                .constraints(constraints)
                .split(inner);
            for (i, card) in c.hand.iter().enumerate() {
                let selected = i == c.selected_hand;
                let pending = c.pending_card == Some(i);
                let title = format!("{} {} ({})", if selected { ">" } else { " " }, card.name(), card.cost());
                let style = if pending {
                    Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)
                } else if selected {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default()
                };
                let block = Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_style(style);
                let text = if selected {
                    let mut spans: Vec<Span> = Vec::new();
                    let mut first = true;
                    for effect in card.effects().iter() {
                        if !first {
                            spans.push(Span::raw(" "));
                        }
                        first = false;
                        match effect {
                            crate::game::cards::Effect::Damage(n) => {
                                let (actual, base) = c
                                    .effect_damage_preview(effect, c.target)
                                    .unwrap_or((*n, *n));
                                let color = if actual > base {
                                    Color::Green
                                } else if actual < base {
                                    Color::Red
                                } else {
                                    Color::White
                                };
                                spans.push(Span::raw("Deal "));
                                spans.push(Span::styled(
                                    actual.to_string(),
                                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                                ));
                                spans.push(Span::raw(" damage."));
                            }
                            crate::game::cards::Effect::DamageAll(n) => {
                                let (actual, base) = c
                                    .effect_damage_preview(effect, c.target)
                                    .unwrap_or((*n, *n));
                                let color = if actual > base {
                                    Color::Green
                                } else if actual < base {
                                    Color::Red
                                } else {
                                    Color::White
                                };
                                spans.push(Span::raw("Deal "));
                                spans.push(Span::styled(
                                    actual.to_string(),
                                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                                ));
                                spans.push(Span::raw(" damage to ALL enemies."));
                            }
                            crate::game::cards::Effect::DamageEqualsBlock => {
                                let (actual, base) = c
                                    .effect_damage_preview(effect, c.target)
                                    .unwrap_or((c.player_block, c.player_block));
                                let color = if actual > base {
                                    Color::Green
                                } else if actual < base {
                                    Color::Red
                                } else {
                                    Color::White
                                };
                                spans.push(Span::raw("Deal "));
                                spans.push(Span::styled(
                                    actual.to_string(),
                                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                                ));
                                spans.push(Span::raw(" damage."));
                            }
                            crate::game::cards::Effect::Block(n) => {
                                spans.push(Span::raw(format!("Gain {} Block.", n)));
                            }
                            crate::game::cards::Effect::Draw(n) => {
                                spans.push(Span::raw(format!("Draw {} card(s).", n)));
                            }
                            crate::game::cards::Effect::Energy(n) => {
                                spans.push(Span::raw(format!("Gain {} Energy.", n)));
                            }
                            crate::game::cards::Effect::LoseHp(n) => {
                                spans.push(Span::raw(format!("Lose {} HP.", n)));
                            }
                            crate::game::cards::Effect::Strength(n) => {
                                spans.push(Span::raw(format!("Gain {} Strength.", n)));
                            }
                            crate::game::cards::Effect::Vulnerable(n) => {
                                spans.push(Span::raw(format!("Apply {} Vulnerable.", n)));
                            }
                            crate::game::cards::Effect::Weak(n) => {
                                spans.push(Span::raw(format!("Apply {} Weak.", n)));
                            }
                            crate::game::cards::Effect::Poison(n) => {
                                spans.push(Span::raw(format!("Apply {} Poison.", n)));
                            }
                        }
                    }
                    if spans.is_empty() {
                        vec![Line::from(card.description())]
                    } else {
                        vec![Line::from(spans)]
                    }
                } else {
                    vec![Line::from(card.description())]
                };
                let p = Paragraph::new(text)
                    .wrap(Wrap { trim: true })
                    .block(block);
                frame.render_widget(p, slots[i]);
            }
        }

        // help
        let help_text = if self.quit_confirm {
            "Quit? press y or Enter to confirm; any other key cancels"
        } else {
            "j/k cards  i/o target  Enter play/confirm  [ ] log scroll  e end turn  q quit"
        };
        let help = Paragraph::new(Line::from(help_text))
            .style(Style::default().fg(Color::DarkGray))
            .block(Block::default().borders(Borders::ALL).title("Controls"));
        frame.render_widget(help, chunks[4]);

        // log window
        let log_area = chunks[5];
        let total = c.log.len();
        let window = log_area.height as usize;
        let window = if window == 0 { 1 } else { window };
        let max_scroll = total.saturating_sub(window);
        if c.log_scroll > max_scroll {
            c.log_scroll = max_scroll;
        }
        let scroll = c.log_scroll;
        let start = total.saturating_sub(window + scroll);
        let end = total.saturating_sub(scroll).min(total);
        let mut log_lines = Vec::new();
        for entry in &c.log[start..end] {
            log_lines.push(Self::colorize_log(entry));
        }
        if log_lines.is_empty() {
            log_lines.push(ratatui::text::Line::from("No log entries"));
        }
        let title = "Log - scroll with [ / ]".to_string();
        let log_block = Block::default().title(title).borders(Borders::ALL);
        frame.render_widget(Paragraph::new(log_lines).block(log_block), log_area);
    }

    fn render_end(&self, frame: &mut Frame, title: &str, color: Color) {
        let area = frame.area();
        let block = Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded);
        let lines = vec![
            Line::from(Span::styled(title, Style::default().fg(color))),
            Line::from(""),
            Line::from("Press Enter or Space to return to menu."),
        ];
        let p = Paragraph::new(lines).alignment(ratatui::layout::Alignment::Center).block(block);
        frame.render_widget(p, area);
    }
}