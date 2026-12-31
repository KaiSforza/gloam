//! The main menu and the way out of a run: which screen is open, not what is on it.

use super::{Mode, Screen, Session};
use crate::command::Command;
use crate::event::GameEvent;

impl Session {
    /// Open the start-run dialog.
    pub fn begin_new_run_dialog(&mut self) {
        self.menu.editing = None;
        self.mode = Mode::NewRun;
    }

    /// Do `cmd` if it is the main menu's or the end of a run's. `None` when it is some other
    /// command's (or the settings', which a screen keeps): nothing was done.
    pub(super) fn apply_menu(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::Quit | Command::QuitGame if !self.can_quit => Some(Vec::new()),
            Command::Quit => {
                self.quit = true;
                Some(Vec::new())
            }
            Command::QuitGame => {
                self.quit_game();
                Some(Vec::new())
            }
            Command::StartRun | Command::QuickPlay => {
                self.menu.quick = cmd == Command::QuickPlay;
                // A saved run would be lost: make sure.
                if self.resume.is_some() {
                    self.ui.confirm_new = true;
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
            Command::OpenSettings => {
                self.options.open = true;
                Some(Vec::new())
            }
            Command::CloseSettings => {
                self.options.open = false;
                Some(Vec::new())
            }
            Command::StepSetting(i) => {
                self.options.step(i);
                Some(Vec::new())
            }
            Command::PickCharacter(i) => {
                self.choose_character(i);
                Some(Vec::new())
            }
            Command::RandomSeed => {
                self.randomize_seed();
                Some(Vec::new())
            }
            Command::EditSeed => {
                self.start_seed_edit();
                Some(Vec::new())
            }
            Command::SeedChar(c) => {
                self.type_seed_char(c);
                Some(Vec::new())
            }
            Command::SeedBackspace => {
                self.seed_backspace();
                Some(Vec::new())
            }
            Command::CancelSeedEdit => {
                self.cancel_seed_edit();
                Some(Vec::new())
            }
            Command::CommitSeed => {
                self.commit_seed();
                Some(Vec::new())
            }
            Command::Begin => {
                self.start_run();
                Some(Vec::new())
            }
            Command::CloseScreen => {
                self.close_screen();
                Some(Vec::new())
            }
            Command::AnswerNewRun(yes) => {
                self.answer_new_run(yes);
                Some(Vec::new())
            }
            Command::OpenLibrary => {
                self.mode = Mode::Library;
                self.ui.library = super::LibraryScreen::default();
                Some(vec![GameEvent::Opened(Mode::Library)])
            }
            Command::OpenHistory => {
                self.mode = Mode::History;
                self.ui.history = super::HistoryScreen {
                    rows: std::mem::take(&mut self.ui.history.rows),
                    ..Default::default()
                };
                self.history_wanted = true;
                Some(vec![GameEvent::Opened(Mode::History)])
            }
            _ => None,
        }
    }
}
