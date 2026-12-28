//! The rest site and the shop: healing, buying and walking out.

use super::{Fight, Session};
use crate::command::Command;
use crate::event::{BuyKind, GameEvent};
use gloam_core::run::RunError;

impl<C: Fight> Session<C> {
    /// Do `cmd` if it is a rest site's or a shop's (or the way out of any room). `None`
    /// when it is some other command's: nothing was done. A refused command leaves a
    /// notice.
    pub(super) fn apply_shop(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        let (result, bought): (Result<(), RunError>, Option<(BuyKind, usize)>) = match cmd {
            Command::RestHeal => (self.run.rest_heal().map(|_| ()), None),
            Command::BuyCard(i) => (self.run.buy_card(i), Some((BuyKind::Card, i))),
            Command::BuyRelic(i) => (self.run.buy_relic(i), Some((BuyKind::Relic, i))),
            Command::BuyIncense(i) => (self.run.buy_incense(i), Some((BuyKind::Incense, i))),
            Command::BuyGray(i) => (self.run.buy_gray(i), Some((BuyKind::Gray, i))),
            Command::Leave => {
                let r = if self.run.event().is_some() {
                    self.run.leave_event()
                } else {
                    self.run.leave_room()
                };
                return Some(self.settle(r, Some(GameEvent::Left)));
            }
            // The cash register does nothing but print a receipt.
            Command::Register => (Ok(()), None),
            _ => return None,
        };
        let event = bought.map(|(kind, index)| GameEvent::Bought { kind, index });
        Some(self.settle(result, event))
    }

    /// Turn a command's result into its events: a refusal leaves a notice and no event.
    pub(super) fn settle(
        &mut self,
        result: Result<(), RunError>,
        event: Option<GameEvent>,
    ) -> Vec<GameEvent> {
        match result {
            Err(e) => {
                self.notice = Some(crate::text::run_error_text(e).to_string());
                Vec::new()
            }
            Ok(()) => event.into_iter().collect(),
        }
    }
}
