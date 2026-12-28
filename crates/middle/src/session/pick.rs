//! Choosing a card of the deck: opening the picker, choosing, backing out.
//!
//! The upgrade preview (`pick_preview`) and the Locket's pick stay here in the session.

use super::{Fight, Pick, Session};
use crate::command::Command;
use crate::event::GameEvent;
use crate::text::run_error_text;
use gloam_core::run::RunError;

impl<C: Fight> Session<C> {
    /// Do `cmd` if it opens, makes or leaves a deck pick. `None` when it is some other
    /// command's.
    pub(super) fn apply_pick(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::RestUpgrade => {
                self.picking = Some(Pick::RestUpgrade);
                Some(Vec::new())
            }
            Command::ShopRemoval => {
                self.picking = Some(Pick::ShopRemoval);
                Some(Vec::new())
            }
            Command::Pick(i) => {
                self.pick_preview = None;
                let pick = self.picking.take();
                let r: Result<(), RunError> = match pick {
                    Some(Pick::QuickOffer(offer)) => self.run.take_offer(offer, Some(i)),
                    Some(Pick::RestUpgrade) => self.run.rest_upgrade(i).map(|_| ()),
                    Some(Pick::ShopRemoval) => self.run.buy_removal(i).map(|_| ()),
                    Some(Pick::Event(option)) => self.run.event_pick(option, i),
                    Some(Pick::Innate) => self.run.choose_innate(i),
                    None => Ok(()),
                };
                let event = pick.map(|_| GameEvent::Picked);
                Some(self.settle(r, event))
            }
            // The Locket's card can't be put off.
            Command::BackFromPick if self.picking == Some(Pick::Innate) => {
                self.notice = Some(run_error_text(RunError::InnatePending).to_string());
                Some(Vec::new())
            }
            Command::BackFromPick => {
                self.picking = None;
                self.pick_preview = None;
                Some(Vec::new())
            }
            _ => None,
        }
    }
}
