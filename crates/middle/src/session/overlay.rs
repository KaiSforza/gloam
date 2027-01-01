//! The viewers over a run's screen: the deck, the piles of a fight and the combat log.

use super::Session;
use crate::cards::{CardView, show_upgraded};
use crate::command::Command;
use crate::event::GameEvent;
use crate::scroll::Scroll;
use crate::tone::Tone;
use gloam_core::card::CardRef;

/// Which viewer is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Deck,
    Piles,
    Log,
    /// The map of the act, to look at.
    Map,
    /// The relics you carry, with what they do.
    Relics,
}

/// The state of the viewers.
#[derive(Clone, Copy, Debug, Default)]
pub struct Viewer {
    pub open: Option<Overlay>,
    /// Which pile (0 draw, 1 discard, 2 exhaust).
    pub tab: usize,
    /// How many lines back from the newest the log is scrolled.
    pub scroll: usize,
    pub view: CardView,
    /// Every card shown upgraded.
    pub upgrades: bool,
    /// How the grid of cards is scrolled (smooth scrolling).
    pub grid: Scroll,
}

impl Session {
    /// The cards the open viewer lists: the deck as filtered and sorted, or a pile (sorted
    /// by name, so a pile doesn't give away what comes next), each with what it costs now
    /// when that differs from the printed cost.
    pub fn viewer_cards(&self) -> Vec<(CardRef, Option<i32>)> {
        let v = &self.ui.viewer;
        let mut items: Vec<(CardRef, Option<i32>)> = match v.open {
            Some(Overlay::Deck) => v
                .view
                .apply(self.run.deck.clone())
                .into_iter()
                .map(|c| (c, None))
                .collect(),
            Some(Overlay::Piles) => self
                .combat
                .as_ref()
                .map(|ui| ui.pile_view(v.tab))
                .unwrap_or_default(),
            Some(Overlay::Log) | Some(Overlay::Map) | Some(Overlay::Relics) | None => Vec::new(),
        };
        if v.upgrades {
            show_upgraded(&mut items);
        }
        items
    }

    /// The sizes of the three piles, when in a fight.
    pub fn pile_sizes(&self) -> [usize; 3] {
        let n = |i| self.combat.as_ref().map_or(0, |ui| ui.pile_refs(i).len());
        [n(0), n(1), n(2)]
    }

    /// The labels of the deck viewer's sort, type and rarity, and whether each is narrowed.
    pub fn viewer_labels(&self) -> Vec<(String, bool)> {
        (0..3).map(|i| self.ui.viewer.view.label(i)).collect()
    }

    /// The combat log, oldest first, each line with its tone.
    pub fn log_lines(&self) -> Vec<(String, Tone)> {
        self.combat
            .iter()
            .flat_map(|ui| ui.log.iter())
            .map(|entry| {
                let tone = if entry.starts_with('!') {
                    Tone::Bad
                } else if entry.starts_with("--") {
                    Tone::Select
                } else {
                    Tone::Text
                };
                (entry.clone(), tone)
            })
            .collect()
    }

    /// The scroll wheel over a grid of cards that is open: the deck or pile viewer, a deck
    /// pick or the library's cards. Smooth scrolling moves it `WHEEL_ROWS` text rows a tick,
    /// leaving the selection where it is; with whole rows nothing happens here (the wheel moves
    /// the selection, as it always did).
    fn wheel_grid(&mut self, ticks: i32) {
        if !self.options.scroll_smooth() {
            return;
        }
        if matches!(self.ui.viewer.open, Some(Overlay::Deck | Overlay::Piles)) {
            self.ui.viewer.grid.wheel(ticks);
        } else if self.picking.is_some() {
            self.ui.pick_grid.wheel(ticks);
        } else if self.mode == super::Mode::Library && self.ui.library.tab == super::LibTab::Cards {
            self.ui.library.grid.wheel(ticks);
        }
    }

    /// Do `cmd` if it is about a viewer. `None` when it is some other command's.
    pub(super) fn apply_overlay(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::OpenViewer(which) => {
                self.ui.viewer = Viewer {
                    open: Some(which),
                    view: self.ui.viewer.view,
                    ..Viewer::default()
                };
                self.ui.tip = None;
                self.ui.look = None;
            }
            Command::OpenPile(tab) => {
                self.ui.viewer = Viewer {
                    open: Some(Overlay::Piles),
                    tab: tab.min(2),
                    view: self.ui.viewer.view,
                    ..Viewer::default()
                };
                self.ui.tip = None;
                self.ui.look = None;
            }
            Command::CloseViewer => self.ui.viewer.open = None,
            Command::ViewerTab(tab) => {
                if self.ui.viewer.open == Some(Overlay::Piles) {
                    self.ui.viewer.tab = tab.min(2);
                    self.ui.viewer.grid.reset();
                }
            }
            Command::ViewerSort(which) => {
                if self.ui.viewer.open == Some(Overlay::Deck) {
                    self.ui.viewer.view.cycle(which);
                    self.ui.viewer.grid.reset();
                }
            }
            Command::ViewerUpgrades => self.ui.viewer.upgrades = !self.ui.viewer.upgrades,
            Command::WheelGrid(ticks) => self.wheel_grid(ticks),
            Command::ScrollLog(by) => {
                let most = self.log_lines().len().saturating_sub(1);
                self.ui.viewer.scroll = self
                    .ui
                    .viewer
                    .scroll
                    .saturating_add_signed(by as isize)
                    .min(most);
            }
            _ => return None,
        }
        Some(Vec::new())
    }
}
