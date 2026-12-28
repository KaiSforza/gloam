//! What does a command: a [`Backend`] holds the game and runs an [`Action`] on it. The text
//! is always built from [`Backend::session`], so only the way a command is done differs.
//! The rules (what is refused, how a target is picked) are the session's.

#[cfg(feature = "gui")]
mod gui;
#[cfg(feature = "tui")]
mod tui;

#[cfg(feature = "gui")]
pub use gui::GuiBackend;
#[cfg(feature = "tui")]
pub use tui::TuiBackend;

use crate::action::{Action, Choice};
use crate::words;
use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::session::{IncenseAct, IncenseTry, Session};

pub trait Backend {
    /// The game, to read.
    fn session(&self) -> &Session;

    /// The game, to change what it holds (a test sets a fight up this way).
    fn session_mut(&mut self) -> &mut Session;

    /// Do `action`, which [`crate::Game`] has already checked with the session's `check_*`
    /// (a hand card that is there, an incense that is held, ...). Errors are what a command
    /// can still find out only by trying: an incense that can't be used now, an enemy that
    /// isn't there.
    fn execute(&mut self, action: Action) -> Result<(), String>;
}

/// The game played straight on a [`Session`], with no screen in between.
///
/// It does not call `Session::after_input` (record a death or a win, queue a save): the
/// text and the run do not depend on it, and a headless game keeps no score list or save.
/// A command dismisses the notice the last one left, as a key press does, before it runs.
pub struct SessionBackend {
    pub session: Session,
}

impl SessionBackend {
    /// A new run of `character` from `seed`, a Quick Play one if `quick`.
    pub fn new(seed: Seed, character: Character, quick: bool) -> SessionBackend {
        let mut session = Session::new(seed);
        session.menu.character = character;
        session.menu.quick = quick;
        session.start_run();
        SessionBackend { session }
    }

    /// Do `act` from the menu of incense slot `slot`.
    fn incense(&mut self, slot: usize, act: IncenseAct) -> Result<(), String> {
        match self.session.incense_numbered(slot, act) {
            IncenseTry::Done => Ok(()),
            _ => Err(words::incense_refused(act).to_string()),
        }
    }
}

impl Backend for SessionBackend {
    fn session(&self) -> &Session {
        &self.session
    }

    fn session_mut(&mut self) -> &mut Session {
        &mut self.session
    }

    fn execute(&mut self, action: Action) -> Result<(), String> {
        self.session.notice = None;
        match action {
            Action::Look(_) => {}
            Action::Play { hand, target } => self
                .session
                .play_numbered(hand, target)
                .map_err(|e| words::aim_card(&e, target, hand))?,
            Action::Discard { hand } => {
                let _ = self.session.play_numbered(hand, None);
            }
            Action::End { .. } => {
                self.session.apply(Command::Combat(CombatCommand::EndTurn));
            }
            Action::Continue => {
                self.session.apply(Command::LeaveFight);
            }
            Action::Node(n) => {
                self.session.enter_node_numbered(n);
            }
            Action::Choose(Choice::Number(n)) => {
                self.session.choose_numbered(n);
            }
            Action::PickHand(n) => {
                self.session.pick_card_numbered(n);
            }
            Action::PickSlot(slot) => self.incense(slot, IncenseAct::Pick)?,
            Action::Burn(slot) => self.incense(slot, IncenseAct::Use)?,
            Action::Throw { slot, target } => {
                self.incense(slot, IncenseAct::Use)?;
                self.session
                    .aim(target)
                    .map_err(|e| words::aim_incense(&e, target, slot))?;
            }
            Action::Drop(slot) => self.incense(slot, IncenseAct::Discard)?,
            // A game turns these into a number before it asks.
            Action::Choose(Choice::Word(_)) | Action::BuyGray(_) => {
                return Err(words::BY_NUMBER.into());
            }
        }
        Ok(())
    }
}
