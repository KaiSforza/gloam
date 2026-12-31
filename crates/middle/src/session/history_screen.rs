//! The run history screen: the finished runs read from the store, how they are narrowed and
//! ordered, and which one is looked at.

use super::Session;
use crate::command::Command;
use crate::event::GameEvent;
use crate::history::HistoryView;
use crate::save::RunSummary;

/// What the history screen is showing.
#[derive(Clone, Debug, Default)]
pub struct HistoryScreen {
    /// Every kept run, as the store gave them.
    pub rows: Vec<RunSummary>,
    pub view: HistoryView,
    /// The run looked at (an index into the narrowed list).
    pub cursor: usize,
    /// The first run shown.
    pub scroll: usize,
    /// The seed search is being typed into.
    pub searching: bool,
}

impl Session {
    /// Give the history the runs read from the store.
    pub fn set_history(&mut self, rows: Vec<RunSummary>) {
        self.ui.history.rows = rows;
        self.history_wanted = false;
        self.history_move(0);
    }

    /// The runs the history shows: narrowed and sorted.
    pub fn history_runs(&self) -> Vec<&RunSummary> {
        self.ui.history.view.apply(&self.ui.history.rows)
    }

    /// Move the cursor by `delta` runs, keeping it in the list and on show.
    fn history_move(&mut self, delta: i32) {
        let len = self.history_runs().len();
        let page = self.ui.history_page.max(1);
        let h = &mut self.ui.history;
        h.cursor = (h.cursor as i32 + delta).clamp(0, (len as i32 - 1).max(0)) as usize;
        if h.cursor < h.scroll {
            h.scroll = h.cursor;
        } else if h.cursor >= h.scroll + page {
            h.scroll = h.cursor + 1 - page;
        }
    }

    /// How many runs the history lists at once, unless a screen with more room says so
    /// (`history_page`).
    pub const HISTORY_ROWS: usize = 14;

    /// Do `cmd` if it is about the history screen. `None` when it is some other command's.
    pub(super) fn apply_history(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::HistoryChip(which) => {
                if which == 2 {
                    self.ui.history.searching = true;
                } else {
                    self.ui.history.view.cycle(which);
                    self.ui.history.cursor = 0;
                    self.ui.history.scroll = 0;
                }
            }
            Command::HistoryRow(i) => {
                self.ui.history.cursor = i.min(self.history_runs().len().saturating_sub(1));
            }
            Command::HistoryMove(by) => self.history_move(by),
            Command::HistoryClear => {
                self.ui.history.view.clear();
                self.ui.history.searching = false;
                self.ui.history.cursor = 0;
                self.ui.history.scroll = 0;
            }
            Command::SearchChar(c) => {
                if self.ui.history.searching {
                    self.ui.history.view.push_search(c);
                    self.ui.history.cursor = 0;
                    self.ui.history.scroll = 0;
                }
            }
            Command::SearchBackspace => {
                if self.ui.history.searching {
                    self.ui.history.view.search.pop();
                    self.ui.history.cursor = 0;
                    self.ui.history.scroll = 0;
                }
            }
            Command::SearchDone => self.ui.history.searching = false,
            Command::SearchCancel => {
                self.ui.history.view.search.clear();
                self.ui.history.searching = false;
                self.ui.history.cursor = 0;
                self.ui.history.scroll = 0;
            }
            _ => return None,
        }
        Some(Vec::new())
    }
}
