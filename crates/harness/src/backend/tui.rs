//! The terminal's game, driven with the keys a player would press. [`TuiBackend`] owns the
//! real `App`, turns an [`Action`] into key presses and lets the `App` do what they mean:
//! it holds no rule of the game. What is refused is the session's ([`crate::Game`] asks it
//! first; the aim and the incense menu are asked of the session or of the `App` itself, and
//! the refusal is worded as [`crate::SessionBackend`] words it).

use super::Backend;
use crate::action::{Action, Choice};
use crate::words;
use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_middle::session::{AimError, Awaiting, IncenseAct, Session};
use gloam_tui::app::App;
use gloam_tui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

/// The game played on the terminal's `App`, one key press at a time. Like the terminal it
/// calls `Session::after_input` on every key (a score recorded, a save queued).
pub struct TuiBackend {
    pub app: App,
}

impl TuiBackend {
    /// A new run of `character` from `seed`, a Quick Play one if `quick`.
    pub fn new(seed: Seed, character: Character, quick: bool) -> TuiBackend {
        let mut app = App::main_menu(seed);
        app.session.menu.character = character;
        app.session.menu.quick = quick;
        app.start_run();
        TuiBackend { app }
    }

    fn key(&mut self, code: KeyCode) {
        self.app
            .handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
    }

    /// Point at hand card `hand` (from 1) and play it.
    fn select_and_press_enter(&mut self, hand: usize) {
        if let Some(ui) = self.app.session.combat.as_mut() {
            ui.select(hand - 1);
        }
        self.key(KeyCode::Enter);
    }

    /// Put the cursor of what waits for a target on the enemy the session says (`target`
    /// as typed), and let go.
    fn aim(&mut self, target: Option<usize>) -> Result<(), AimError> {
        if let Some(pick) = self.app.session.aim_at(target)? {
            if let Some(t) = self
                .app
                .session
                .combat
                .as_mut()
                .and_then(|ui| ui.targeting.as_mut())
            {
                t.cursor = pick;
            }
            self.key(KeyCode::Enter);
        }
        Ok(())
    }

    /// Open the menu over incense slot `slot` (from 1) and press `key` on it; the menu that
    /// stays open is a row that was shut.
    fn incense(&mut self, slot: usize, act: IncenseAct, key: KeyCode) -> Result<(), String> {
        self.app.open_incense_menu(slot - 1);
        self.key(key);
        match self.app.incense_menu.take() {
            Some(_) => Err(words::incense_refused(act).to_string()),
            None => Ok(()),
        }
    }
}

impl Backend for TuiBackend {
    fn session(&self) -> &Session {
        &self.app.session
    }

    fn session_mut(&mut self) -> &mut Session {
        &mut self.app.session
    }

    fn execute(&mut self, action: Action) -> Result<(), String> {
        self.app.session.notice = None;
        match action {
            Action::Look(_) => {}
            Action::Play { hand, target } => {
                self.select_and_press_enter(hand);
                self.aim(target)
                    .map_err(|e| words::aim_card(&e, target, hand))?;
            }
            Action::Discard { hand } => self.select_and_press_enter(hand),
            Action::End { .. } => self.key(KeyCode::Char('e')),
            Action::Continue => self.key(KeyCode::Enter),
            Action::Node(n) => {
                self.app.cursor = n - 1;
                self.key(KeyCode::Enter);
            }
            Action::Choose(Choice::Number(n)) => {
                if self.app.session.awaiting() == Some(Awaiting::Offer) {
                    // Cards 1 to 3 are the keys 1 to 3.
                    self.key(KeyCode::Char(char::from_digit(n as u32, 10).unwrap_or('1')));
                } else {
                    self.app.cursor = n - 1;
                    self.key(KeyCode::Enter);
                    // A card to remove is marked first; a text driver does it in one go.
                    if self.app.session.removal_selected().is_some() {
                        self.key(KeyCode::Enter);
                    }
                }
            }
            Action::PickHand(n) => self.select_and_press_enter(n),
            Action::PickSlot(slot) => self.incense(slot, IncenseAct::Pick, KeyCode::Enter)?,
            Action::Burn(slot) => self.incense(slot, IncenseAct::Use, KeyCode::Enter)?,
            Action::Throw { slot, target } => {
                self.incense(slot, IncenseAct::Use, KeyCode::Enter)?;
                self.aim(target)
                    .map_err(|e| words::aim_incense(&e, target, slot))?;
            }
            Action::Drop(slot) => self.incense(slot, IncenseAct::Discard, KeyCode::Char('d'))?,
            // A game turns these into a number before it asks.
            Action::Choose(Choice::Word(_)) | Action::BuyGray(_) => {
                return Err(words::BY_NUMBER.into());
            }
        }
        Ok(())
    }
}
