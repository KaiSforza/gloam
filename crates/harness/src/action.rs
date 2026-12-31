//! A command as text, parsed: what a player (or a script) asked for, before the game is
//! asked anything. Numbers start at 1, as the screen lists them.

use gloam_middle::session::{Answer, LineName};

/// A command that only looks: it changes nothing and is not kept in the game's file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Help,
    Deck,
    Relics,
    Piles,
    Map,
    Incense,
    /// The last N lines of the fight's log (20 when no number is given).
    Log(usize),
}

/// Which line `choose` takes: its number, or a word that names it so that the numbers
/// moving as lines are taken can't pick the wrong one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    Number(usize),
    Word(String),
}

/// What a command asks the game to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Look(Look),
    /// `play H [T]`: hand card H, on enemy T if it needs a target.
    Play {
        hand: usize,
        target: Option<usize>,
    },
    /// `discard H`: hand card H, when the game asks for a discard.
    Discard {
        hand: usize,
    },
    /// `end` (or `end anyway`, which skips the second thought about cards left in hand).
    End {
        anyway: bool,
    },
    /// `continue`: leave a finished fight.
    Continue,
    /// `node N`: go to map node N.
    Node(usize),
    /// `choose N` or `choose word`: option N of any other screen, or of an offer in a fight.
    Choose(Choice),
    /// `buy gray N`: the shop's gray card N, whichever line it is listed on.
    BuyGray(usize),
    /// `pick H`: hand card H, when a card asks for one. (The parser can't tell this from
    /// [`Action::PickSlot`]: [`crate::Game`] turns it into one when the game asks for an
    /// incense.)
    PickHand(usize),
    /// `pick S`: incense slot S, when a card asks for one (Second Breath).
    PickSlot(usize),
    /// `burn S`: the incense in slot S works on you, or on everyone it reaches.
    Burn(usize),
    /// `throw S [T]`: the incense in slot S at enemy T.
    Throw {
        slot: usize,
        target: Option<usize>,
    },
    /// `drop S`: discard the incense in slot S unused.
    Drop(usize),
}

/// The line of a screen that a word for `choose` names.
pub(crate) fn line_name(word: &str) -> Option<LineName> {
    Some(match word {
        "done" => LineName::Done,
        "gold" => LineName::Gold,
        "card" | "cards" => LineName::Card,
        "incense" => LineName::Incense,
        "relic" => LineName::Relic,
        "leave" | "continue" | "proceed" | "back" => LineName::Leave,
        _ => return None,
    })
}

/// A command split into words, with the checks in the order the game has always made them:
/// the named `choose`, then the numbers, then the verb. A prompt that the game is waiting on
/// is checked between the numbers and the verb ([`crate::Game`] does it), so the line is
/// taken apart in pieces rather than all at once.
pub(crate) struct Line<'a> {
    command: &'a str,
    words: Vec<&'a str>,
    anyway: bool,
}

impl<'a> Line<'a> {
    pub(crate) fn new(command: &'a str) -> Line<'a> {
        let mut words: Vec<&str> = command.split_whitespace().collect();
        // `end anyway` is `end` without the second thought about cards left in hand.
        let anyway = words == ["end", "anyway"];
        if anyway {
            words.pop();
        }
        Line {
            command,
            words,
            anyway,
        }
    }

    /// What kind of answer this is to a prompt of the fight.
    pub(crate) fn answer(&self) -> Answer {
        match self.verb() {
            Some("choose") => Answer::Choose,
            Some("pick") => Answer::Pick,
            Some("end") => Answer::End,
            _ => Answer::Other,
        }
    }

    /// The first word.
    pub(crate) fn verb(&self) -> Option<&'a str> {
        self.words.first().copied()
    }

    /// `choose WORD`, when the word is not a number.
    pub(crate) fn named_choose(&self) -> Option<Result<Action, String>> {
        let (Some(&"choose"), [word]) = (self.words.first(), &self.words[1..]) else {
            return None;
        };
        if word.parse::<usize>().is_ok() {
            return None;
        }
        Some(if line_name(word).is_some() {
            Ok(Action::Choose(Choice::Word((*word).to_string())))
        } else {
            Err(format!(
                "{word:?} is not a number; use choose N, or choose gold, card, relic, incense, done or leave"
            ))
        })
    }

    /// The numbers after the verb (`buy gray N` has a word before its number).
    pub(crate) fn numbers(&self) -> Result<Vec<usize>, String> {
        let skip = if self.verb() == Some("buy") { 2 } else { 1 };
        self.words
            .iter()
            .skip(skip)
            .map(|w| {
                w.parse::<usize>()
                    .map_err(|_| format!("{w:?} is not a number"))
            })
            .collect()
    }

    /// The command itself, given its numbers.
    pub(crate) fn action(&self, nums: &[usize]) -> Result<Action, String> {
        Ok(match (self.verb(), nums) {
            (Some("play"), [hand, rest @ ..]) if rest.len() <= 1 => Action::Play {
                hand: *hand,
                target: rest.first().copied(),
            },
            (Some("discard"), [hand, rest @ ..]) if rest.len() <= 1 => {
                Action::Discard { hand: *hand }
            }
            (Some("play" | "discard"), _) => return Err("use: play H [T] or discard H".into()),
            (Some("end"), []) => Action::End {
                anyway: self.anyway,
            },
            (Some("continue"), []) => Action::Continue,
            (Some("node"), [n]) => Action::Node(*n),
            (Some("choose"), [n]) => Action::Choose(Choice::Number(*n)),
            (Some("pick"), [h]) => Action::PickHand(*h),
            (Some("pick"), _) => return Err("use: pick H".into()),
            (Some("burn"), [s]) => Action::Burn(*s),
            (Some("throw"), [s]) => Action::Throw {
                slot: *s,
                target: None,
            },
            (Some("throw"), [s, t]) => Action::Throw {
                slot: *s,
                target: Some(*t),
            },
            (Some("drop"), [s]) => Action::Drop(*s),
            (Some("buy"), [n]) if self.words.get(1) == Some(&"gray") => Action::BuyGray(*n),
            (Some("buy"), _) => return Err("use: buy gray N".into()),
            (Some("burn" | "throw" | "drop"), _) => {
                return Err("use: burn S, throw S [T], drop S".into());
            }
            _ => {
                return Err(format!("unknown command {:?}; try help", self.command));
            }
        })
    }
}

/// The looking command a line is, if it is one. Only its first word counts.
fn look(command: &str) -> Option<Look> {
    let mut words = command.split_whitespace();
    Some(match words.next()? {
        "help" => Look::Help,
        "deck" => Look::Deck,
        "relics" => Look::Relics,
        "piles" => Look::Piles,
        "map" => Look::Map,
        "incense" => Look::Incense,
        "log" => Look::Log(words.next().and_then(|w| w.parse().ok()).unwrap_or(20)),
        _ => return None,
    })
}

impl Action {
    /// The looking command a line is, if it is one.
    pub(crate) fn look(command: &str) -> Option<Look> {
        look(command.trim())
    }

    /// Read a command. (A game does this in pieces, with its own checks between them; this
    /// is the whole of it, for anyone who only wants to know what a line says.)
    pub fn parse(command: &str) -> Result<Action, String> {
        let command = command.trim();
        if let Some(look) = look(command) {
            return Ok(Action::Look(look));
        }
        let line = Line::new(command);
        if let Some(named) = line.named_choose() {
            return named;
        }
        line.action(&line.numbers()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_read_as_they_are_listed() {
        let ok = |c: &str| Action::parse(c).unwrap();
        assert_eq!(
            ok("play 2 1"),
            Action::Play {
                hand: 2,
                target: Some(1)
            }
        );
        assert_eq!(
            ok("play 2"),
            Action::Play {
                hand: 2,
                target: None
            }
        );
        assert_eq!(ok("discard 3"), Action::Discard { hand: 3 });
        assert_eq!(ok("end"), Action::End { anyway: false });
        assert_eq!(ok("end anyway"), Action::End { anyway: true });
        assert_eq!(ok("continue"), Action::Continue);
        assert_eq!(ok("node 2"), Action::Node(2));
        assert_eq!(ok("choose 4"), Action::Choose(Choice::Number(4)));
        assert_eq!(
            ok("choose gold"),
            Action::Choose(Choice::Word("gold".into()))
        );
        assert_eq!(ok("buy gray 2"), Action::BuyGray(2));
        assert_eq!(ok("pick 1"), Action::PickHand(1));
        assert_eq!(ok("burn 1"), Action::Burn(1));
        assert_eq!(
            ok("throw 2 1"),
            Action::Throw {
                slot: 2,
                target: Some(1)
            }
        );
        assert_eq!(ok("drop 3"), Action::Drop(3));
        assert_eq!(ok("  log 5 "), Action::Look(Look::Log(5)));
        assert_eq!(ok("log"), Action::Look(Look::Log(20)));
        assert_eq!(ok("deck"), Action::Look(Look::Deck));
    }

    #[test]
    fn a_bad_line_says_what_is_wrong() {
        let err = |c: &str| Action::parse(c).unwrap_err();
        assert!(err("play").contains("use: play H [T] or discard H"));
        assert!(err("play 1 2 3").contains("use: play"));
        assert!(err("play x").contains("not a number"));
        assert!(err("choose dance").contains("not a number"));
        assert!(err("dance").contains("unknown command"));
        assert!(err("end 1").contains("unknown command"));
        assert!(err("buy relic 1").contains("use: buy gray N"));
        assert!(err("burn").contains("use: burn S"));
        assert!(err("pick").contains("use: pick H"));
    }
}
