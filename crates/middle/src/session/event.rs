//! Event rooms: choosing an option.

use super::{Fight, Pick, Session};
use crate::command::Command;
use crate::event::GameEvent;

impl<C: Fight> Session<C> {
    /// Do `cmd` if it is an event option. `None` when it is some other command's.
    pub(super) fn apply_event(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        let Command::EventOption(i) = cmd else {
            return None;
        };
        let needs_card = self
            .run
            .event_options()
            .get(i)
            .is_some_and(|(o, ok)| *ok && o.pick().is_some());
        if needs_card {
            self.picking = Some(Pick::Event(i));
            return Some(Vec::new());
        }
        let r = self.run.event_choose(i);
        // A choice of gray cards opens as the usual card reward screen.
        self.rewards_open = r.is_ok() && self.run.rewards.is_some();
        self.reward_cards_open = false;
        Some(self.settle(r, None))
    }
}
