//! The ancient's offer and the spoils: taking, closing and leaving them.

use super::{Screen, Session};
use crate::command::Command;
use crate::event::{ClaimKind, GameEvent};
use crate::text::run_error_text;
use gloam_core::run::{Room, RunError};

impl Session {
    /// Walk away from the spoils. In Quick Play's shop the rare-card choice is an
    /// offer that is spent once opened, so what is left of it is gone.
    pub fn leave_rewards(&mut self) {
        self.rewards_open = false;
        self.reward_cards_open = false;
        self.debt_paid = None;
        if matches!(self.run.room, Some(Room::QuickShop(_))) {
            self.run.leave_rewards();
        }
    }

    /// Shut the card picker over the spoils.
    pub fn close_card_picker(&mut self) {
        self.reward_cards_open = false;
    }

    /// Do `cmd` if it is the ancient's or the spoils'. `None` when it is some other
    /// command's: nothing was done. A refused command leaves a notice.
    pub(super) fn apply_rewards(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        // What a claim takes, read before it is gone.
        let claimed = match (cmd, &self.run.rewards) {
            (Command::RewardCard(i), Some(rw)) => rw
                .cards
                .as_ref()
                .and_then(|c| c.get(i))
                .copied()
                .map(ClaimKind::Card),
            (Command::Gold, Some(rw)) => rw.gold.map(ClaimKind::Gold),
            (Command::RewardGoldInstead, Some(_)) => {
                Some(ClaimKind::Gold(self.run.gold_for_skipping_cards()))
            }
            (Command::RewardRelic, _) => Some(ClaimKind::Relic),
            (Command::RewardIncense, _) => Some(ClaimKind::Incense),
            _ => None,
        };
        let result: Result<(), RunError> = match cmd {
            Command::Boon(i) => {
                let r = self.run.choose_boon(i);
                // A card choice arrives as rewards.
                self.rewards_open = self.run.rewards.is_some();
                r
            }
            Command::Gold => self.run.claim_gold(),
            Command::RewardGoldInstead => self.run.claim_gold_instead_of_card(),
            Command::RewardCards => {
                self.reward_cards_open = true;
                Ok(())
            }
            Command::CloseCards => {
                self.close_card_picker();
                Ok(())
            }
            Command::RewardCard(i) => {
                self.reward_cards_open = false;
                self.run.claim_card(i)
            }
            Command::RewardIncense => self.run.claim_incense(),
            Command::RewardRelic => self.run.claim_relic(),
            Command::Proceed => {
                self.leave_rewards();
                Ok(())
            }
            Command::CloseSpoils => {
                if self.screen() == Screen::Rewards {
                    if self.reward_cards_open {
                        self.close_card_picker();
                    } else {
                        self.leave_rewards();
                    }
                }
                Ok(())
            }
            Command::ReviewRewards => {
                self.rewards_open = self.run.rewards.is_some();
                self.reward_cards_open = false;
                Ok(())
            }
            _ => return None,
        };
        let mut events = Vec::new();
        match result {
            Err(e) => self.notice = Some(run_error_text(e).to_string()),
            Ok(()) => {
                if let Some(kind) = claimed {
                    let index = match cmd {
                        Command::RewardCard(i) => i,
                        _ => 0,
                    };
                    events.push(GameEvent::Claimed { kind, index });
                }
            }
        }
        Some(events)
    }
}
