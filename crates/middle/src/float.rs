//! What a screen floats up from a combatant as the fight's rules say things happen.

use crate::tone::Tone;
use gloam_core::event::{Combatant, Event};

/// A short word or number to float up from a combatant when `event` happens: the damage
/// that got through, what a block took, block, healing and the changes to a status.
pub fn float_text(event: &Event) -> Option<(Combatant, String, Tone)> {
    match event {
        Event::Damage {
            target,
            hp_loss,
            blocked,
            ..
        } => {
            if *hp_loss > 0 {
                Some((*target, format!("-{hp_loss}"), Tone::Hp))
            } else if *blocked > 0 {
                Some((*target, "Blocked".to_string(), Tone::Block))
            } else {
                None
            }
        }
        Event::BlockGained { who, amount } if *amount > 0 => {
            Some((*who, format!("+{amount} Block"), Tone::Block))
        }
        Event::Healed { amount } if *amount > 0 => {
            Some((Combatant::Player, format!("+{amount}"), Tone::Good))
        }
        Event::StatusChanged {
            who, status, delta, ..
        } if *delta != 0 => {
            let tone = if *delta > 0 { Tone::Keyword } else { Tone::Dim };
            Some((*who, format!("{} {:+}", status.name(), delta), tone))
        }
        _ => None,
    }
}

/// The big word that crosses the fight when a turn begins.
pub fn banner_text(event: &Event) -> Option<String> {
    match event {
        Event::TurnStarted { turn } => Some(format!("Turn {turn}")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_starting_is_announced() {
        assert_eq!(
            banner_text(&Event::TurnStarted { turn: 3 }),
            Some("Turn 3".to_string())
        );
        assert_eq!(banner_text(&Event::Shuffled), None);
    }

    #[test]
    fn damage_that_got_through_is_a_number_and_a_block_is_a_word() {
        let hit = |hp_loss, blocked| Event::Damage {
            target: Combatant::Player,
            amount: hp_loss + blocked,
            blocked,
            hp_loss,
            hp_left: 10,
        };
        assert_eq!(float_text(&hit(4, 2)).map(|f| f.1), Some("-4".to_string()));
        assert_eq!(
            float_text(&hit(0, 3)).map(|f| f.1),
            Some("Blocked".to_string())
        );
        assert_eq!(float_text(&hit(0, 0)), None);
    }
}
