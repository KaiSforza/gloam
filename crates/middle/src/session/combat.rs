//! A fight's input: the commands of [`CombatCommand`], each a call to the fight's
//! [`CombatSession`](crate::combat_session::CombatSession).

use super::{Fight, Session};
use crate::command::{CombatCommand, Command};
use crate::event::GameEvent;

impl<C: Fight> Session<C> {
    /// Do `cmd` if it is a fight's. `None` when it is some other command's. With no fight
    /// in progress it does nothing. The events say what the rules did; they also stay
    /// queued in the fight for whoever animates it.
    pub(super) fn apply_combat(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        let Command::Combat(cmd) = cmd else {
            return None;
        };
        let Some(fight) = self.combat.as_mut() else {
            return Some(Vec::new());
        };
        let before = fight.session().queued_events().len();
        match cmd {
            CombatCommand::Select(i) => fight.select_card(i),
            CombatCommand::Play(i) | CombatCommand::PickCard(i) | CombatCommand::Discard(i) => {
                fight.play_card(i)
            }
            CombatCommand::PlaySelected => {
                let selected = fight.session().selected;
                fight.play_card(selected);
            }
            CombatCommand::Target(enemy) => {
                let s = fight.session_mut();
                let alive = s.combat.enemies.get(enemy).is_some_and(|e| e.is_alive());
                if let Some(t) = s.targeting.as_mut()
                    && alive
                {
                    t.cursor = enemy;
                }
            }
            CombatCommand::ConfirmTarget => fight.session_mut().confirm_target(),
            CombatCommand::EndTurn => fight.session_mut().end_turn(),
            CombatCommand::UseIncense { slot, target } => {
                let s = fight.session_mut();
                s.use_incense(slot);
                // One aimed at an enemy is now asking for it: aim it and throw.
                if let Some(enemy) = target
                    && s.targeting.is_some()
                    && s.combat.enemies.get(enemy).is_some_and(|e| e.is_alive())
                {
                    if let Some(t) = s.targeting.as_mut() {
                        t.cursor = enemy;
                    }
                    s.confirm_target();
                }
            }
            CombatCommand::PickIncense(slot) => fight.session_mut().pick_incense(slot),
            CombatCommand::ChooseOffered(i) => fight.session_mut().choose(i),
            CombatCommand::DiscardIncense(slot) => fight.session_mut().discard_incense(slot),
        }
        let queued = fight.session().queued_events();
        Some(
            queued[before.min(queued.len())..]
                .iter()
                .cloned()
                .map(GameEvent::Combat)
                .collect(),
        )
    }
}
