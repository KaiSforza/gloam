//! A fight's input: the commands of [`CombatCommand`], each a call to the fight's
//! [`CombatSession`](crate::combat_session::CombatSession).

use super::Session;
use crate::command::{CombatCommand, Command};
use crate::event::GameEvent;

impl Session {
    /// Do `cmd` if it is a fight's. `None` when it is some other command's. With no fight
    /// in progress it does nothing. The events say what the rules did; they also stay
    /// queued in the fight for whoever animates it.
    pub(super) fn apply_combat(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        let Command::Combat(cmd) = cmd else {
            return None;
        };
        if matches!(cmd, CombatCommand::HoverAway | CombatCommand::HoverCard(_)) {
            self.ui.tip = None;
        }
        let confirm_cards = self.options.confirm_cards();
        let Some(fight) = self.combat.as_mut() else {
            return Some(Vec::new());
        };
        // Whether a played card waits to be confirmed is the option as it stands now.
        fight.confirm_cards = confirm_cards;
        // Once the fight is over it takes no input but leaving it, which is not a fight
        // command. The four that used to be refused by the rules (and say so in the log)
        // still are, so that the log reads as it always did.
        if !fight.input_open()
            && !matches!(
                cmd,
                CombatCommand::EndTurn
                    | CombatCommand::UseIncense { .. }
                    | CombatCommand::PickIncense(_)
                    | CombatCommand::DiscardIncense(_)
            )
        {
            return Some(Vec::new());
        }
        let before = fight.queued_events().len();
        match cmd {
            CombatCommand::Select(i) => fight.select(i),
            CombatCommand::HoverCard(i) => fight.hover_card(i),
            CombatCommand::HoverOffer(i) => fight.hover_offer(i),
            CombatCommand::HoverAway => fight.hover_away(),
            CombatCommand::Play(i) | CombatCommand::PickCard(i) | CombatCommand::Discard(i) => {
                fight.play(i)
            }
            CombatCommand::PlaySelected => {
                let selected = fight.selected;
                fight.play(selected);
            }
            CombatCommand::Target(enemy) => {
                let s = &mut *fight;
                let alive = s.combat.enemies.get(enemy).is_some_and(|e| e.is_alive());
                if let Some(t) = s.targeting.as_mut()
                    && alive
                {
                    t.cursor = enemy;
                }
            }
            CombatCommand::ConfirmTarget => fight.confirm_target(),
            CombatCommand::AimAndConfirm(enemy) => fight.click_enemy(enemy),
            CombatCommand::ClickPlayer => fight.click_player(),
            CombatCommand::CancelTargeting => fight.cancel_targeting(),
            CombatCommand::MoveTarget(delta) => fight.move_target(delta),
            CombatCommand::MoveOffer(delta) => fight.move_offer(delta),
            CombatCommand::MoveSelection(delta) => fight.move_selection(delta),
            CombatCommand::EndTurn => fight.end_turn(),
            CombatCommand::UseIncense { slot, target } => {
                let s = &mut *fight;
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
            CombatCommand::PickIncense(slot) => fight.pick_incense(slot),
            CombatCommand::ChooseOffered(i) => fight.choose(i),
            CombatCommand::DiscardIncense(slot) => fight.discard_incense(slot),
        }
        let queued = fight.queued_events();
        Some(
            queued[before.min(queued.len())..]
                .iter()
                .cloned()
                .map(GameEvent::Combat)
                .collect(),
        )
    }
}
