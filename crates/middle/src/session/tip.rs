//! What the pointer rests on besides a card, and the menu over an incense: both are things a
//! front end shows, asked for by commands.

use super::Session;
use crate::command::Command;
use crate::event::GameEvent;
use crate::text::{
    Line, PileKind, card_tooltip, end_turn_tooltip, enemy_label, enemy_tooltip, energy_tooltip,
    incense_tooltip, mush_tooltip, pile_tooltip, player_tooltip, relic_tooltip,
};
use crate::tone::Tone;
use gloam_core::status::Status;

/// What the pointer can rest on to be told what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    Player,
    Mush,
    Enemy(usize),
    Energy,
    Pile(PileKind),
    EndTurn,
    Relic(usize),
    Incense(usize),
}

/// A popup: a title, the tone of the title, and what it says.
pub struct Popup {
    pub title: String,
    pub tone: Tone,
    pub lines: Vec<Line>,
}

impl Session {
    /// What to show for the thing being pointed at, if there is one in a state to be.
    pub fn popup(&self) -> Option<Popup> {
        let fight = self.combat.as_ref();
        let Some(tip) = self.ui.tip else {
            return self.card_popup();
        };
        let none = |_: Status| String::new();
        match tip {
            Tip::Player => {
                let c = &fight?.combat;
                Some(Popup {
                    title: self.run.character.name().to_string(),
                    tone: Tone::Accent,
                    lines: player_tooltip(c, &none),
                })
            }
            Tip::Mush => {
                let mush = fight?.combat.mush()?;
                Some(Popup {
                    title: "Mush".to_string(),
                    tone: Tone::Good,
                    lines: mush_tooltip(mush),
                })
            }
            Tip::Enemy(i) => {
                let c = &fight?.combat;
                (i < c.enemies.len()).then(|| Popup {
                    title: enemy_label(c, i),
                    tone: Tone::Attack,
                    lines: enemy_tooltip(c, i, &none),
                })
            }
            Tip::Energy => Some(Popup {
                title: "Energy".to_string(),
                tone: Tone::Energy,
                lines: energy_tooltip(&fight?.combat),
            }),
            Tip::EndTurn => Some(Popup {
                title: "End Turn".to_string(),
                tone: Tone::Accent,
                lines: end_turn_tooltip(&fight?.combat),
            }),
            Tip::Pile(kind) => {
                let c = &fight?.combat;
                let count = match kind {
                    PileKind::Draw => c.draw.len(),
                    PileKind::Discard => c.discard.len(),
                    PileKind::Exhaust => c.exhaust.len(),
                };
                Some(Popup {
                    title: kind.title().to_string(),
                    tone: Tone::Text,
                    lines: pile_tooltip(kind, count),
                })
            }
            Tip::Relic(i) => {
                let relic = self.run.relics.get(i).copied()?;
                Some(Popup {
                    title: relic.name().to_string(),
                    tone: Tone::Accent,
                    lines: relic_tooltip(relic),
                })
            }
            Tip::Incense(slot) => {
                let id = self.incense_in(slot)?;
                Some(Popup {
                    title: id.name().to_string(),
                    tone: Tone::IncenseOf(id),
                    lines: incense_tooltip(id),
                })
            }
        }
    }

    /// What the card being pointed at in the hand says, when none of the rest is pointed at
    /// and no enemy is being aimed for.
    fn card_popup(&self) -> Option<Popup> {
        let fight = self.combat.as_ref()?;
        if !fight.focused
            || fight.targeting.is_some()
            || fight.confirming.is_some()
            || fight.is_over()
        {
            return None;
        }
        let card = fight.combat.hand.get(fight.selected)?.card_ref();
        Some(Popup {
            title: card.def().display_name(),
            tone: Tone::Text,
            lines: card_tooltip(card),
        })
    }

    /// Do `cmd` if it is about a popup or the incense menu. `None` when it is some other
    /// command's.
    pub(super) fn apply_tip(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::Look(i) => {
                self.ui.look = i;
                self.ui.tip = None;
                Some(Vec::new())
            }
            Command::Tip(tip) => {
                self.ui.tip = tip;
                self.ui.look = None;
                // Pointing at something else lets go of the hand.
                if tip.is_some()
                    && let Some(f) = self.combat.as_mut()
                {
                    f.hover_away();
                }
                Some(Vec::new())
            }
            Command::OpenIncense(slot) => {
                self.ui.incense_menu = self.incense_in(slot).map(|_| slot);
                self.ui.tip = None;
                Some(Vec::new())
            }
            Command::CloseIncense => {
                self.ui.incense_menu = None;
                Some(Vec::new())
            }
            Command::IncenseRow(slot, row) => {
                // A shut row leaves the menu up (and a notice); anything else is done with it.
                if self.incense_row(slot, row) != super::IncenseTry::Refused {
                    self.ui.incense_menu = None;
                }
                Some(Vec::new())
            }
            _ => None,
        }
    }
}
