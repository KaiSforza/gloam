//! What the screens around a run decide: scoring and quitting, the new-run dialog's seed and
//! character, backing out of a pick, reopening the spoils.

use super::{Mode, Pick, Screen, Session};
use crate::history::is_seed_char;
use crate::text::run_error_text;
use gloam_core::character::Character;
use gloam_core::run::RunError;
use gloam_core::score::{Score, score_for};
use gloam_core::seed::{SEED_CHARS, Seed};

/// What backing out of a deck pick did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickCancel {
    /// There was no pick to back out of.
    Nothing,
    /// An upgrade preview was put away; the card at this place of the deck is back in the list.
    Previewed(usize),
    /// The pick can't be put off (the Locket's): a notice says so.
    Refused,
    /// The pick was closed.
    Closed,
}

impl Session {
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

    /// The words of the question asked before leaving the game from inside a run.
    pub fn quit_dialog(&self) -> QuitDialog {
        QuitDialog {
            question: if self.can_quit {
                "Leave Gloam?"
            } else {
                "Go to the main menu?"
            },
            saved: format!(
                "Your run is saved (seed {}); Continue resumes it.",
                self.run.seed
            ),
            menu: "Menu leaves it saved and goes to the main menu.",
            can_quit: self.can_quit,
        }
    }

    /// Leave the game: a win on the victory screen is kept however you leave.
    pub fn quit_game(&mut self) {
        if !self.can_quit {
            return;
        }
        self.keep_a_win();
        self.quit = true;
    }

    /// Call after each input has been handled: a death is scored, and the saved run follows
    /// the run in progress.
    pub fn after_input(&mut self) {
        self.record_if_ended();
        // Nothing that is saved changed since the last time: nothing to snapshot.
        if self.queued_at != Some(self.changes) {
            self.queue_save();
        }
    }

    /// Close a screen of its own (the library, the history, the start-run dialog) and show
    /// the title again. A run is left alone, and so is the seed field (unlike
    /// [`Session::back_to_menu`], which leaves the run saved).
    pub fn close_screen(&mut self) {
        self.mode = Mode::Menu;
    }

    /// Answer the question about throwing away the saved run: yes opens the start-run
    /// dialog.
    pub fn answer_new_run(&mut self, yes: bool) {
        self.ui.confirm_new = false;
        if yes {
            self.begin_new_run_dialog();
        }
    }

    // ---- the seed and the character ----

    /// Replace the seed field with a fresh random seed.
    pub fn randomize_seed(&mut self) {
        self.menu.seed = Seed::random();
        self.menu.editing = None;
    }

    /// Start typing a seed.
    pub fn start_seed_edit(&mut self) {
        self.menu.editing = Some(String::new());
    }

    /// Give up typing the seed; it stays as it was.
    pub fn cancel_seed_edit(&mut self) {
        self.menu.editing = None;
    }

    /// Type `c` into the seed field: capitals only, letters and digits up to a seed's
    /// length, dashes where wanted. Anything else is ignored, as is a key when the field
    /// is not being edited.
    pub fn type_seed_char(&mut self, c: char) {
        let Some(text) = self.menu.editing.as_mut() else {
            return;
        };
        if !is_seed_char(c) {
            return;
        }
        let letters = text.chars().filter(|c| *c != '-').count();
        if c == '-' || letters < SEED_CHARS {
            text.push(c.to_ascii_uppercase());
        }
    }

    /// Delete the last typed character of the seed field.
    pub fn seed_backspace(&mut self) {
        if let Some(text) = self.menu.editing.as_mut() {
            text.pop();
        }
    }

    /// Set the seed from what was typed. Text that is not a seed leaves a notice and keeps
    /// the field open.
    pub fn commit_seed(&mut self) {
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

    /// Step the chosen character by `delta`, wrapping.
    pub fn step_character(&mut self, delta: i32) {
        let all = Character::ALL;
        let at = all
            .iter()
            .position(|c| *c == self.menu.character)
            .unwrap_or(0) as i32;
        self.menu.character = all[(at + delta).rem_euclid(all.len() as i32) as usize];
    }

    /// Choose the character at place `index` of [`Character::ALL`], if there is one.
    pub fn choose_character(&mut self, index: usize) {
        if let Some(c) = Character::ALL.get(index) {
            self.menu.character = *c;
        }
    }

    // ---- picks and spoils ----

    /// Back out of a deck pick: put away the upgrade preview if one is showing, else close
    /// the pick. The Locket's pick can't be put off.
    pub fn cancel_pick(&mut self) -> PickCancel {
        if let Some(i) = self.ui.pick_preview.take() {
            return PickCancel::Previewed(i);
        }
        if self.picking == Some(Pick::Innate) {
            self.notice = Some(run_error_text(RunError::InnatePending).to_string());
            return PickCancel::Refused;
        }
        if self.picking.take().is_some() {
            PickCancel::Closed
        } else {
            PickCancel::Nothing
        }
    }

    /// Show the spoils again, if there are any left and the screen is one that can (the
    /// map, the end of an act, the win). True when they are showing.
    pub fn reopen_rewards(&mut self) -> bool {
        if !matches!(
            self.screen(),
            Screen::Map | Screen::ActComplete | Screen::Victory
        ) {
            return false;
        }
        self.rewards_open = self.run.rewards.is_some();
        self.rewards_open
    }

    /// The floor of the run as the screen counts it from 1 (0 before the first room).
    pub fn floor_shown(&self) -> usize {
        self.run
            .position
            .map_or(0, |p| crate::text::shown_floor(self.run.map.node(p).floor))
    }
}

/// What the question before leaving the game says.
#[derive(Clone, Debug)]
pub struct QuitDialog {
    pub question: &'static str,
    /// Says the run is kept, and which one.
    pub saved: String,
    /// Says what going to the menu instead does.
    pub menu: &'static str,
    /// The game can be quit: offer Quit game as well as Menu.
    pub can_quit: bool,
}
