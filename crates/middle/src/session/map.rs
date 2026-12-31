//! The map: walking to a room, going back to the last one, and on to the next act.

use super::{Screen, Session};
use crate::command::Command;
use crate::event::GameEvent;
use gloam_core::map::NodeKind;

impl Session {
    /// Do `cmd` if it moves about the map. `None` when it is some other command's: nothing
    /// was done. A refused command leaves a notice.
    pub(super) fn apply_map(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::PeekRoom(id) => {
                self.ui.map_peek = id;
                self.ui.tip = None;
                Some(Vec::new())
            }
            Command::EnterNode(id) => Some(match self.run.enter_node(id) {
                Ok(kind) => {
                    self.ui.map_peek = None;
                    // A chest is opened on the rewards screen at once.
                    self.rewards_open = kind == NodeKind::Treasure && self.run.rewards.is_some();
                    self.sync();
                    vec![GameEvent::Entered(kind)]
                }
                Err(e) => self.settle(Err(e), None),
            }),
            Command::ReturnToRoom => {
                if self.run.left_room.is_none() {
                    return Some(Vec::new());
                }
                let r = self.run.return_to_room();
                Some(self.settle(r, Some(GameEvent::Returned)))
            }
            Command::GoBack => Some(match self.screen() {
                Screen::Map => {
                    if self.reopen_rewards() {
                        Vec::new()
                    } else {
                        self.do_command(Command::ReturnToRoom)
                    }
                }
                Screen::ActComplete | Screen::Victory => {
                    self.reopen_rewards();
                    Vec::new()
                }
                _ => Vec::new(),
            }),
            Command::NextAct => {
                let r = self.run.next_act();
                self.rewards_open = false;
                Some(self.settle(r, Some(GameEvent::ActChanged)))
            }
            _ => None,
        }
    }
}
