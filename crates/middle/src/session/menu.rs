//! The main menu and the way out of a run: which screen is open, not what is on it.

use super::{Fight, Mode, Screen, Session};
use crate::command::Command;
use crate::event::GameEvent;

impl<C: Fight> Session<C> {
    /// Open the start-run dialog.
    pub fn begin_new_run_dialog(&mut self) {
        self.menu.editing = None;
        self.mode = Mode::NewRun;
    }

    /// Do `cmd` if it is the main menu's or the end of a run's. `None` when it is some other
    /// command's (or the settings', which a screen keeps): nothing was done.
    pub(super) fn apply_menu(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::Quit => {
                self.quit = true;
                Some(Vec::new())
            }
            Command::StartRun | Command::QuickPlay => {
                self.menu.quick = cmd == Command::QuickPlay;
                // A saved run would be lost: make sure.
                if self.resume.is_some() {
                    self.confirm_new = true;
                    Some(vec![GameEvent::AskNewRun])
                } else {
                    self.begin_new_run_dialog();
                    Some(Vec::new())
                }
            }
            Command::Continue => {
                if self.resume.is_some() {
                    self.continue_run();
                    Some(vec![GameEvent::RunResumed])
                } else {
                    Some(Vec::new())
                }
            }
            Command::BackToMenu | Command::FinishRun => {
                // A run that ends is scored first; leaving the victory screen any way
                // at all keeps the win.
                if cmd == Command::FinishRun || self.screen() == Screen::Victory {
                    self.record_run();
                }
                self.back_to_menu();
                Some(vec![GameEvent::LeftRun])
            }
            Command::OpenLibrary => {
                self.mode = Mode::Library;
                Some(vec![GameEvent::Opened(Mode::Library)])
            }
            Command::OpenHistory => {
                self.mode = Mode::History;
                Some(vec![GameEvent::Opened(Mode::History)])
            }
            _ => None,
        }
    }
}
