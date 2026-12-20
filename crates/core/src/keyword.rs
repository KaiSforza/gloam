//! Game words that card text uses and the UI explains: statuses, card
//! keywords and a few core terms. The card text generator marks these so
//! they can be highlighted, and the UI shows [`Keyword::explain`] when a card
//! is looked at.

use crate::status::Status;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Keyword {
    Weak,
    Vulnerable,
    Frail,
    Strength,
    Dexterity,
    Poison,
    Spore,
    Grow,
    Block,
    Energy,
    Exhaust,
    Retain,
    Ethereal,
    Innate,
    Discard,
    Unplayable,
    Eternal,
    /// A card that costs X.
    X,
    /// Explained for Power cards; never found in card text.
    Power,
}

impl Keyword {
    pub const ALL: [Keyword; 19] = [
        Keyword::Weak,
        Keyword::Vulnerable,
        Keyword::Frail,
        Keyword::Strength,
        Keyword::Dexterity,
        Keyword::Poison,
        Keyword::Spore,
        Keyword::Grow,
        Keyword::Block,
        Keyword::Energy,
        Keyword::Exhaust,
        Keyword::Retain,
        Keyword::Ethereal,
        Keyword::Innate,
        Keyword::Discard,
        Keyword::Unplayable,
        Keyword::Eternal,
        Keyword::X,
        Keyword::Power,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Keyword::Weak => "Weak",
            Keyword::Vulnerable => "Vulnerable",
            Keyword::Frail => "Frail",
            Keyword::Strength => "Strength",
            Keyword::Dexterity => "Dexterity",
            Keyword::Poison => "Poison",
            Keyword::Spore => "Spore",
            Keyword::Grow => "Grow",
            Keyword::Block => "Block",
            Keyword::Energy => "Energy",
            Keyword::Exhaust => "Exhaust",
            Keyword::Retain => "Retain",
            Keyword::Ethereal => "Ethereal",
            Keyword::Innate => "Innate",
            Keyword::Discard => "Discard",
            Keyword::Unplayable => "Unplayable",
            Keyword::Eternal => "Eternal",
            Keyword::X => "X",
            Keyword::Power => "Power",
        }
    }

    /// What the word means in play. Numbers here match the engine's rules.
    pub fn explain(self) -> &'static str {
        match self {
            Keyword::Weak => Status::Weak.explain(),
            Keyword::Vulnerable => Status::Vulnerable.explain(),
            Keyword::Frail => Status::Frail.explain(),
            Keyword::Strength => Status::Strength.explain(),
            Keyword::Dexterity => Status::Dexterity.explain(),
            Keyword::Poison => Status::Poison.explain(),
            Keyword::Spore => Status::Spore.explain(),
            Keyword::Grow => {
                "Add the stated amount to Mush’s current and max HP. If he’s absent, he appears with that much current and max HP."
            }
            Keyword::Block => {
                "Absorbs damage before HP does. It is lost at the \
                 start of its owner's next turn."
            }
            Keyword::Energy => {
                "Spent to play cards. You get it back at the start of each turn: \
                 3 for the Haunter and Witch, 2 for the Keeper."
            }
            Keyword::Exhaust => {
                "When played, the card is removed from the rest of \
                 the fight instead of being discarded."
            }
            Keyword::Retain => "Stays in your hand at the end of your turn.",
            Keyword::Ethereal => "If still in your hand at the end of your turn, it is exhausted.",
            Keyword::Innate => "Always in your opening hand.",
            Keyword::Discard => {
                "Discarding because of a card's effect triggers \"if \
                 discarded\" text and Spite. Cards you didn't play at the \
                 end of turn are discarded without triggering anything."
            }
            Keyword::Unplayable => {
                "Can't be played. It sits in your hand until you discard it or the \
                 fight ends."
            }
            Keyword::Eternal => {
                "Once it is in your deck it stays for the rest of the run: it can't be \
                 removed or transformed."
            }
            Keyword::X => {
                "Playing it spends all your Energy. X is the Energy spent. A card that \
                 says \"X times\" does its effects that many times."
            }
            Keyword::Power => {
                "Played once. Its effect lasts for the rest of the fight, \
                 and the card leaves your piles."
            }
        }
    }

    pub fn is_debuff(self) -> bool {
        matches!(
            self,
            Keyword::Weak | Keyword::Vulnerable | Keyword::Frail | Keyword::Poison | Keyword::Spore
        )
    }

    /// The keyword for a status, if the status is one of the explained ones.
    pub fn of_status(status: Status) -> Option<Keyword> {
        Some(match status {
            Status::Weak => Keyword::Weak,
            Status::Vulnerable => Keyword::Vulnerable,
            Status::Frail => Keyword::Frail,
            Status::Strength => Keyword::Strength,
            Status::Dexterity => Keyword::Dexterity,
            Status::Poison => Keyword::Poison,
            Status::Spore => Keyword::Spore,
            _ => return None,
        })
    }

    /// The keyword a single word of card text stands for.
    fn of_word(word: &str) -> Option<Keyword> {
        Some(match word {
            "Weak" => Keyword::Weak,
            "Vulnerable" => Keyword::Vulnerable,
            "Frail" => Keyword::Frail,
            "Strength" => Keyword::Strength,
            "Dexterity" => Keyword::Dexterity,
            "Poison" => Keyword::Poison,
            "Spore" => Keyword::Spore,
            "Grow" | "grow" => Keyword::Grow,
            "Block" => Keyword::Block,
            "Energy" => Keyword::Energy,
            "Exhaust" => Keyword::Exhaust,
            "Retain" => Keyword::Retain,
            "Ethereal" => Keyword::Ethereal,
            "Innate" => Keyword::Innate,
            "Discard" | "discard" | "discarded" => Keyword::Discard,
            "Unplayable" => Keyword::Unplayable,
            "Eternal" => Keyword::Eternal,
            "X" => Keyword::X,
            _ => return None,
        })
    }
}

/// Split `text` into plain pieces and keyword pieces, in order. The pieces
/// joined together are exactly `text`.
pub fn split_keywords(text: &str) -> Vec<(Option<Keyword>, String)> {
    let mut out: Vec<(Option<Keyword>, String)> = Vec::new();
    let mut plain = String::new();
    let mut word = String::new();
    let flush_word = |word: &mut String, plain: &mut String, out: &mut Vec<_>| {
        if word.is_empty() {
            return;
        }
        match Keyword::of_word(word) {
            Some(k) => {
                if !plain.is_empty() {
                    out.push((None, std::mem::take(plain)));
                }
                out.push((Some(k), std::mem::take(word)));
            }
            None => plain.push_str(&std::mem::take(word)),
        }
    };
    for c in text.chars() {
        if c.is_alphabetic() {
            word.push(c);
        } else {
            flush_word(&mut word, &mut plain, &mut out);
            plain.push(c);
        }
    }
    flush_word(&mut word, &mut plain, &mut out);
    if !plain.is_empty() {
        out.push((None, plain));
    }
    out
}

#[cfg(test)]
mod tests;
