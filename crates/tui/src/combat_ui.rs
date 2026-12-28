//! UI-side state for a fight: whether the hand is being pointed at. The game-input half
//! (selection, targeting, the log) is [`CombatSession`], reached through `Deref`.

use gloam_core::combat::Combat;
use gloam_core::encounter::EncounterId;
use gloam_core::rewards::RoomKind;
use std::ops::{Deref, DerefMut};

pub use gloam_middle::combat_session::{CombatSession, Targeting};
pub use gloam_middle::text::{action_error_text, describe, enemy_label};

#[derive(Clone, Debug)]
pub struct CombatUi {
    pub session: CombatSession,
    /// Whether the selected card is being pointed at, by the mouse or a key. When it is not,
    /// no card is lifted and the whole hand rests.
    pub focused: bool,
}

impl Deref for CombatUi {
    type Target = CombatSession;
    fn deref(&self) -> &CombatSession {
        &self.session
    }
}

impl DerefMut for CombatUi {
    fn deref_mut(&mut self) -> &mut CombatSession {
        &mut self.session
    }
}

impl gloam_middle::session::Fight for CombatUi {
    fn from_session(session: CombatSession) -> CombatUi {
        CombatUi {
            session,
            focused: false,
        }
    }

    fn session(&self) -> &CombatSession {
        &self.session
    }

    fn session_mut(&mut self) -> &mut CombatSession {
        &mut self.session
    }

    // The mouse and keys also say where the player points: these keep `focused`.
    fn select_card(&mut self, index: usize) {
        self.select(index);
    }

    fn play_card(&mut self, index: usize) {
        self.play(index);
    }
}

impl CombatUi {
    pub fn new(combat: Combat, kind: RoomKind, encounter: EncounterId) -> CombatUi {
        CombatUi {
            session: CombatSession::new(combat, kind, encounter),
            focused: false,
        }
    }

    pub fn select(&mut self, index: usize) {
        self.session.select(index);
        self.focused = true;
    }

    pub fn move_selection(&mut self, delta: i32) {
        if self.session.combat.hand.is_empty() {
            return;
        }
        self.session.move_selection(delta);
        self.focused = true;
    }

    pub fn play_selected(&mut self) {
        self.play(self.session.selected);
    }

    /// Play (or, while discarding, discard) the card at `hand_index`.
    pub fn play(&mut self, hand_index: usize) {
        let in_hand = hand_index < self.session.combat.hand.len();
        self.session.play(hand_index);
        if in_hand {
            self.focused = true;
        }
    }
}
