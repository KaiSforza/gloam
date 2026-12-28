//! The commands that only look: they change nothing and are not kept in a game's file.

use crate::action::Look;
use crate::text::HELP;
use gloam_core::card::CardRef;
use gloam_middle::play_text::{card_line, incense_text, map_text};
use gloam_middle::session::Session;

/// What looking at `look` says.
pub fn look(session: &Session, look: Look) -> String {
    match look {
        Look::Help => HELP.to_string(),
        Look::Deck => {
            // In the order a card to upgrade or remove is picked from, with its number.
            let names: Vec<String> = session
                .run
                .deck
                .iter()
                .enumerate()
                .map(|(i, c)| format!("{:>2}. {}", i + 1, card_line(c)))
                .collect();
            format!("Deck ({}):\n{}", names.len(), names.join("\n"))
        }
        Look::Relics => {
            let lines: Vec<String> = session
                .run
                .relics
                .iter()
                .map(|r| format!("{}: {}", r.name(), r.description()))
                .collect();
            format!("Relics ({}):\n{}", lines.len(), lines.join("\n"))
        }
        Look::Piles => {
            let Some(ui) = session.combat.as_ref() else {
                return "not in a fight".into();
            };
            let pile = |name: &str, cards: Vec<CardRef>| {
                let mut v: Vec<String> = cards.iter().map(|c| c.def().display_name()).collect();
                v.sort();
                format!("{name} ({}): {}", v.len(), v.join(", "))
            };
            // The draw pile is sorted, so it doesn't give away what comes next.
            [
                pile("Draw", ui.pile_refs(0)),
                pile("Discard", ui.pile_refs(1)),
                pile("Exhausted", ui.pile_refs(2)),
            ]
            .join("\n")
        }
        Look::Map => map_text(&session.run, &session.available_nodes()),
        Look::Incense => incense_text(&session.incense_held()),
        Look::Log(n) => match session.combat.as_ref() {
            Some(ui) => {
                let from = ui.log.len().saturating_sub(n);
                ui.log[from..].join("\n")
            }
            None => "not in a fight".into(),
        },
    }
}
