//! The viewers over a run's screen: the deck, the piles of a fight and the combat log.

use super::Session;
use crate::cards::{CardView, show_upgraded};
use crate::command::Command;
use crate::event::GameEvent;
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
}

impl Session {
    /// The cards the open viewer lists: the deck as filtered and sorted, or a pile (sorted
    /// by name, so a pile doesn't give away what comes next), each with what it costs now
    /// when that differs from the printed cost.
    pub fn viewer_cards(&self) -> Vec<(CardRef, Option<i32>)> {
        let v = &self.viewer;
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
            Some(Overlay::Log) | Some(Overlay::Map) | None => Vec::new(),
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
        (0..3).map(|i| self.viewer.view.label(i)).collect()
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

    /// Do `cmd` if it is about a viewer. `None` when it is some other command's.
    pub(super) fn apply_overlay(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::OpenViewer(which) => {
                self.viewer = Viewer {
                    open: Some(which),
                    view: self.viewer.view,
                    ..Viewer::default()
                };
                self.tip = None;
                self.look = None;
            }
            Command::OpenPile(tab) => {
                self.viewer = Viewer {
                    open: Some(Overlay::Piles),
                    tab: tab.min(2),
                    view: self.viewer.view,
                    ..Viewer::default()
                };
                self.tip = None;
                self.look = None;
            }
            Command::CloseViewer => self.viewer.open = None,
            Command::ViewerTab(tab) => {
                if self.viewer.open == Some(Overlay::Piles) {
                    self.viewer.tab = tab.min(2);
                }
            }
            Command::ViewerSort(which) => {
                if self.viewer.open == Some(Overlay::Deck) {
                    self.viewer.view.cycle(which);
                }
            }
            Command::ViewerUpgrades => self.viewer.upgrades = !self.viewer.upgrades,
            Command::ScrollLog(by) => {
                let most = self.log_lines().len().saturating_sub(1);
                self.viewer.scroll = self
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
