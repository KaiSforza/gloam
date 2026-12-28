//! Choosing an entry of the screen by its place, and the commands no other file owns:
//! leaving a finished fight, and dropping incense outside one.

use super::Session;
use crate::command::{CombatCommand, Command};
use crate::event::GameEvent;
use crate::text::run_error_text;
use gloam_core::event_room::PickKind;

impl Session {
    /// Take entry `index` (0 first) of [`Session::entries`]. A disabled entry is refused
    /// with a notice (and the notice is the error). On an upgrade pick the first choice of a
    /// card only previews it ([`GameEvent::PreviewShown`]); the second applies the pick.
    /// Going back with a preview showing only clears it ([`GameEvent::PreviewCleared`]).
    /// Otherwise the entry's command is done like [`Session::apply`] does it.
    pub fn choose(&mut self, index: usize) -> Result<Vec<GameEvent>, String> {
        let entries = self.entries();
        let Some(entry) = entries.get(index) else {
            return Err("There is no such choice.".to_string());
        };
        if !entry.enabled {
            let text = if entry.price.is_some() {
                "You can't buy that."
            } else {
                "You can't choose that."
            };
            self.notice = Some(text.to_string());
            return Err(text.to_string());
        }
        if self.pick_kind() == Some(PickKind::Upgrade) {
            match entry.choice {
                // The first choice shows the card and what it becomes; the second one
                // upgrades it.
                Command::Pick(i) if self.pick_preview != Some(i) => {
                    self.pick_preview = Some(i);
                    return Ok(vec![GameEvent::PreviewShown(i)]);
                }
                Command::BackFromPick if let Some(i) = self.pick_preview.take() => {
                    return Ok(vec![GameEvent::PreviewCleared(i)]);
                }
                _ => {}
            }
        }
        Ok(self.apply(entry.choice))
    }

    /// Do `cmd` if it is leaving a fight or dropping incense. `None` when it is some other
    /// command's.
    pub(super) fn apply_upkeep(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::LeaveFight => {
                self.finish_fight();
                Some(Vec::new())
            }
            Command::DropIncense(slot) => {
                if self.combat.is_some() {
                    return self.apply_combat(Command::Combat(CombatCommand::DiscardIncense(slot)));
                }
                if let Err(e) = self.run.discard_incense(slot) {
                    self.notice = Some(run_error_text(e).to_string());
                }
                Some(Vec::new())
            }
            _ => None,
        }
    }
}
