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
    Block,
    Energy,
    Exhaust,
    Retain,
    Ethereal,
    Innate,
    Discard,
    Unplayable,
    Eternal,
    /// Explained for Power cards; never found in card text.
    Power,
}

impl Keyword {
    pub const ALL: [Keyword; 16] = [
        Keyword::Weak,
        Keyword::Vulnerable,
        Keyword::Frail,
        Keyword::Strength,
        Keyword::Dexterity,
        Keyword::Poison,
        Keyword::Block,
        Keyword::Energy,
        Keyword::Exhaust,
        Keyword::Retain,
        Keyword::Ethereal,
        Keyword::Innate,
        Keyword::Discard,
        Keyword::Unplayable,
        Keyword::Eternal,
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
            Keyword::Block => "Block",
            Keyword::Energy => "Energy",
            Keyword::Exhaust => "Exhaust",
            Keyword::Retain => "Retain",
            Keyword::Ethereal => "Ethereal",
            Keyword::Innate => "Innate",
            Keyword::Discard => "Discard",
            Keyword::Unplayable => "Unplayable",
            Keyword::Eternal => "Eternal",
            Keyword::Power => "Power",
        }
    }

    /// What the word means in play. Numbers here match the engine's rules.
    pub fn explain(self) -> &'static str {
        match self {
            Keyword::Weak => {
                "Deals 25% less attack damage. Lasts that many turns, \
                 counting down by 1 at the end of its owner's turn."
            }
            Keyword::Vulnerable => {
                "Takes 50% more attack damage. Lasts that many turns, \
                 counting down by 1 at the end of its owner's turn."
            }
            Keyword::Frail => {
                "Gains 25% less Block. Lasts that many turns, \
                 counting down by 1 at the end of its owner's turn."
            }
            Keyword::Strength => "Adds to each attack's damage. Lasts the whole fight.",
            Keyword::Dexterity => "Adds to each Block you gain. Lasts the whole fight.",
            Keyword::Poison => {
                "At the start of its turn, loses that much HP (Block \
                 does not help), then Poison drops by 1."
            }
            Keyword::Block => {
                "Absorbs damage before HP does. It is lost at the \
                 start of its owner's next turn."
            }
            Keyword::Energy => "Spent to play cards. You get 3 at the start of each turn.",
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
            Keyword::Power => {
                "Played once. Its effect lasts for the rest of the fight, \
                 and the card leaves your piles."
            }
        }
    }

    pub fn is_debuff(self) -> bool {
        matches!(
            self,
            Keyword::Weak | Keyword::Vulnerable | Keyword::Frail | Keyword::Poison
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
            "Block" => Keyword::Block,
            "Energy" => Keyword::Energy,
            "Exhaust" => Keyword::Exhaust,
            "Retain" => Keyword::Retain,
            "Ethereal" => Keyword::Ethereal,
            "Innate" => Keyword::Innate,
            "Discard" | "discard" | "discarded" => Keyword::Discard,
            "Unplayable" => Keyword::Unplayable,
            "Eternal" => Keyword::Eternal,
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
mod tests {
    use super::*;

    #[test]
    fn every_keyword_has_a_name_and_an_explanation() {
        for k in Keyword::ALL {
            assert!(!k.name().is_empty() && k.explain().len() > 20, "{k:?}");
        }
        let mut names: Vec<_> = Keyword::ALL.iter().map(|k| k.name()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), Keyword::ALL.len());
    }

    #[test]
    fn words_found_in_text_are_split_out_and_rejoin_losslessly() {
        let text =
            "Deal 4 damage. Apply 2 Weak to ALL enemies. If discarded: Gain 1 Energy. Exhaust.";
        let parts = split_keywords(text);
        let joined: String = parts.iter().map(|(_, s)| s.as_str()).collect();
        assert_eq!(joined, text);
        let kws: Vec<Keyword> = parts.iter().filter_map(|(k, _)| *k).collect();
        assert_eq!(
            kws,
            vec![
                Keyword::Weak,
                Keyword::Discard,
                Keyword::Energy,
                Keyword::Exhaust
            ]
        );
    }

    #[test]
    fn only_whole_words_match() {
        // "Poisoned" and "Blocks" are not the keywords.
        let parts = split_keywords("Poisoned Blocks Weakest");
        assert!(parts.iter().all(|(k, _)| k.is_none()));
        let parts = split_keywords("Block.");
        assert_eq!(parts[0], (Some(Keyword::Block), "Block".to_string()));
    }

    #[test]
    fn status_keywords_match_status_names() {
        for s in [
            Status::Weak,
            Status::Vulnerable,
            Status::Frail,
            Status::Strength,
            Status::Dexterity,
            Status::Poison,
        ] {
            assert_eq!(Keyword::of_status(s).unwrap().name(), s.name());
        }
        assert_eq!(Keyword::of_status(Status::Miasma), None);
    }

    #[test]
    fn debuffs_are_marked() {
        assert!(Keyword::Weak.is_debuff() && Keyword::Poison.is_debuff());
        assert!(!Keyword::Block.is_debuff() && !Keyword::Exhaust.is_debuff());
    }
}
