//! The menu over one incense: what can be done with it now, and doing it.

use super::Session;
use crate::command::{CombatCommand, Command};
use gloam_core::combat::Phase;
use gloam_core::incense::{IncenseId, Reach, SLOTS};

/// What can be done with an incense from its menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncenseAct {
    /// Burn it, or throw it (aimed at one enemy): in a fight, on your turn.
    Use,
    /// Use it again and keep it, when a card asks for an incense (Second Breath).
    Pick,
    /// Throw it away unused: any time but the enemies' turn.
    Discard,
    Back,
}

/// How a row of the incense menu went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncenseTry {
    /// There is no such row (or no incense in the slot).
    Missing,
    /// The row is shut right now: a notice says so, and the menu stays.
    Refused,
    /// The row was done (or was Back): the menu is finished with.
    Done,
}

impl Session {
    /// The incense held now: in a fight, the fight's (what has been used there is gone even
    /// though the run hears of it only when the fight is over).
    pub fn incense_held(&self) -> [Option<IncenseId>; SLOTS] {
        match &self.combat {
            Some(ui) => ui.combat.incense,
            None => self.run.incense,
        }
    }

    /// The incense in `slot`, if there is one.
    pub fn incense_in(&self, slot: usize) -> Option<IncenseId> {
        self.incense_held().get(slot).copied().flatten()
    }

    /// Whether the enemies, or the end of the fight, stop an incense being touched.
    fn incense_locked(&self) -> bool {
        self.combat.as_ref().is_some_and(|ui| {
            !matches!(
                ui.combat.phase,
                Phase::PlayerTurn | Phase::Discarding { .. }
            )
        })
    }

    /// The rows of the menu over the incense in `slot`: what it says, what it does, and
    /// whether it can be done now.
    pub fn incense_rows(&self, slot: usize) -> Vec<(IncenseAct, String, bool)> {
        let Some(id) = self.incense_in(slot) else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        if let Some(ui) = &self.combat {
            if ui.combat.phase == Phase::PickingIncense {
                let ready = id.reach() != Reach::Ally;
                rows.push((IncenseAct::Pick, "Pick".to_string(), ready));
            } else {
                let ready = ui.combat.phase == Phase::PlayerTurn
                    && (id.reach() != Reach::Ally || ui.combat.mush().is_some());
                rows.push((IncenseAct::Use, id.verb().to_string(), ready));
            }
        }
        // Outside a fight, an incense that works on you alone can be burned too.
        if self.combat.is_none() && id.usable_out_of_combat() {
            rows.push((IncenseAct::Use, id.verb().to_string(), true));
        }
        rows.push((
            IncenseAct::Discard,
            "Discard".to_string(),
            !self.incense_locked(),
        ));
        rows.push((IncenseAct::Back, "Back".to_string(), true));
        rows
    }

    /// Do row `row` of the menu over `slot`. A shut row leaves the notice "You can't do that
    /// right now." and does nothing.
    pub fn incense_row(&mut self, slot: usize, row: usize) -> IncenseTry {
        let rows = self.incense_rows(slot);
        let Some((act, _, enabled)) = rows.get(row).cloned() else {
            return IncenseTry::Missing;
        };
        if !enabled {
            self.notice = Some("You can't do that right now.".to_string());
            return IncenseTry::Refused;
        }
        match act {
            IncenseAct::Back => {}
            IncenseAct::Use if self.combat.is_none() => {
                // A refusal says why in the notice and leaves the menu open.
                self.notice = None;
                self.apply(Command::BurnIncense(slot));
                if self.notice.is_some() {
                    return IncenseTry::Refused;
                }
            }
            IncenseAct::Use => {
                self.apply(Command::Combat(CombatCommand::UseIncense {
                    slot,
                    target: None,
                }));
            }
            IncenseAct::Pick => {
                self.apply(Command::Combat(CombatCommand::PickIncense(slot)));
            }
            IncenseAct::Discard => {
                self.apply(Command::DropIncense(slot));
            }
        }
        IncenseTry::Done
    }
}
