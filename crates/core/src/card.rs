//! Card definitions. Each card is data: a cost and a list of [`Effect`]s.

use crate::combat::{calc_attack, calc_block};
use crate::status::{Status, Statuses};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    Attack,
    Skill,
    Power,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardTarget {
    /// The player picks one living enemy.
    Enemy,
    AllEnemies,
    /// No target needed (block, draw, self buffs).
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Attack damage, `hits` times on each target.
    Damage {
        amount: i32,
        hits: u32,
    },
    Block(i32),
    /// Apply a status to the card's target(s).
    Apply {
        status: Status,
        amount: i32,
    },
    /// Apply a status to the player.
    ApplySelf {
        status: Status,
        amount: i32,
    },
    Draw(u32),
    Energy(i32),
    /// The player chooses this many cards from hand to discard.
    /// Must be the last effect on a card.
    Discard(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardDef {
    pub name: &'static str,
    pub cost: i32,
    pub kind: CardKind,
    pub target: CardTarget,
    pub effects: Vec<Effect>,
    pub exhaust: bool,
}

/// A piece of a card's rules text. Numbers that statuses can change (damage,
/// block) are kept apart so the UI can color them: green when the real value
/// is higher than the printed one, red when lower.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment {
    Text(String),
    /// `shown` is what will really happen; `base` is the printed value.
    Number {
        shown: i32,
        base: i32,
    },
}

fn text(s: impl Into<String>) -> Segment {
    Segment::Text(s.into())
}

impl CardDef {
    /// Rules text with damage and block adjusted for the player's statuses
    /// (Strength, Weak, Dexterity, Frail) and, if `target` is given, that
    /// enemy's (Vulnerable). Generated from the effects, so text and
    /// behaviour can't drift.
    pub fn segments(&self, player: &Statuses, target: Option<&Statuses>) -> Vec<Segment> {
        let none = Statuses::default();
        let target = target.unwrap_or(&none);
        let to_all = if self.target == CardTarget::AllEnemies {
            " to ALL enemies"
        } else {
            ""
        };
        let mut sentences: Vec<Vec<Segment>> = Vec::new();
        for e in &self.effects {
            sentences.push(match *e {
                Effect::Damage { amount, hits } => {
                    let shown = calc_attack(amount, player, target);
                    let times = if hits == 1 {
                        String::new()
                    } else {
                        format!(" {hits} times")
                    };
                    vec![
                        text("Deal "),
                        Segment::Number {
                            shown,
                            base: amount,
                        },
                        text(format!(" damage{times}{to_all}.")),
                    ]
                }
                Effect::Block(n) => vec![
                    text("Gain "),
                    Segment::Number {
                        shown: calc_block(n, player),
                        base: n,
                    },
                    text(" Block."),
                ],
                Effect::Apply { status, amount } => {
                    vec![text(format!("Apply {amount} {}{to_all}.", status.name()))]
                }
                Effect::ApplySelf { status, amount } => {
                    vec![text(format!("Gain {amount} {}.", status.name()))]
                }
                Effect::Draw(n) => vec![text(format!("Draw {n}."))],
                Effect::Energy(n) => vec![text(format!("Gain {n} Energy."))],
                Effect::Discard(n) => vec![text(format!("Discard {n}."))],
            });
        }
        if self.exhaust {
            sentences.push(vec![text("Exhaust.")]);
        }

        // Join sentences and merge neighbouring text.
        let mut out: Vec<Segment> = Vec::new();
        for (i, sentence) in sentences.into_iter().enumerate() {
            if i > 0 {
                out.push(text(" "));
            }
            out.extend(sentence);
        }
        let mut merged: Vec<Segment> = Vec::new();
        for seg in out {
            match (merged.last_mut(), &seg) {
                (Some(Segment::Text(prev)), Segment::Text(next)) => prev.push_str(next),
                _ => merged.push(seg),
            }
        }
        merged
    }

    /// Plain rules text with the printed numbers.
    pub fn description(&self) -> String {
        self.segments(&Statuses::default(), None)
            .iter()
            .map(|s| match s {
                Segment::Text(t) => t.clone(),
                Segment::Number { shown, .. } => shown.to_string(),
            })
            .collect()
    }

    /// What the card's first attack does to `target`: (damage per hit
    /// with statuses applied, printed damage, number of hits).
    pub fn damage_preview(&self, player: &Statuses, target: &Statuses) -> Option<(i32, i32, u32)> {
        self.effects.iter().find_map(|e| match *e {
            Effect::Damage { amount, hits } => {
                Some((calc_attack(amount, player, target), amount, hits))
            }
            _ => None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardId {
    Cut,
    Shroud,
    Fade,
    Sting,
    VenomKiss,
    Flurry,
    Gale,
    Siphon,
}

impl CardId {
    pub const ALL: [CardId; 8] = [
        CardId::Cut,
        CardId::Shroud,
        CardId::Fade,
        CardId::Sting,
        CardId::VenomKiss,
        CardId::Flurry,
        CardId::Gale,
        CardId::Siphon,
    ];

    /// Cards that can appear as combat rewards (everything but the starters).
    pub const REWARD_POOL: [CardId; 4] = [
        CardId::VenomKiss,
        CardId::Flurry,
        CardId::Gale,
        CardId::Siphon,
    ];

    pub fn def(self) -> CardDef {
        use CardKind::*;
        use CardTarget as T;
        use Effect::*;
        let (name, cost, kind, target, effects, exhaust) = match self {
            CardId::Cut => (
                "Cut",
                1,
                Attack,
                T::Enemy,
                vec![Damage { amount: 6, hits: 1 }],
                false,
            ),
            CardId::Shroud => ("Shroud", 1, Skill, T::None, vec![Block(5)], false),
            CardId::Fade => ("Fade", 1, Skill, T::None, vec![Block(7), Discard(1)], false),
            CardId::Sting => (
                "Sting",
                0,
                Attack,
                T::Enemy,
                vec![
                    Damage { amount: 3, hits: 1 },
                    Apply {
                        status: Status::Weak,
                        amount: 1,
                    },
                ],
                false,
            ),
            CardId::VenomKiss => (
                "Venom Kiss",
                1,
                Skill,
                T::Enemy,
                vec![Apply {
                    status: Status::Poison,
                    amount: 5,
                }],
                false,
            ),
            CardId::Flurry => (
                "Flurry",
                1,
                Attack,
                T::Enemy,
                vec![Damage { amount: 3, hits: 3 }],
                false,
            ),
            CardId::Gale => (
                "Gale",
                1,
                Attack,
                T::AllEnemies,
                vec![Damage { amount: 4, hits: 1 }],
                false,
            ),
            CardId::Siphon => ("Siphon", 1, Skill, T::None, vec![Draw(2)], true),
        };
        CardDef {
            name,
            cost,
            kind,
            target,
            effects,
            exhaust,
        }
    }
}

/// A specific card in the deck. `uid` distinguishes duplicates (so the UI can
/// track one card as it moves between piles).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Card {
    pub uid: u32,
    pub id: CardId,
}

/// The Haunter's starting deck.
pub fn haunter_starter_deck() -> Vec<CardId> {
    let mut deck = vec![CardId::Cut; 5];
    deck.extend([CardId::Shroud; 5]);
    deck.push(CardId::Fade);
    deck.push(CardId::Sting);
    deck
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_deck_has_twelve_cards() {
        assert_eq!(haunter_starter_deck().len(), 12);
    }

    #[test]
    fn reward_pool_has_no_starter_cards() {
        let starter = haunter_starter_deck();
        for c in CardId::REWARD_POOL {
            assert!(!starter.contains(&c), "{c:?}");
        }
        assert!(CardId::REWARD_POOL.len() >= 3);
    }

    #[test]
    fn discard_is_always_last_effect() {
        for id in CardId::ALL {
            let effects = id.def().effects;
            for (i, e) in effects.iter().enumerate() {
                if matches!(e, Effect::Discard(_)) {
                    assert_eq!(i, effects.len() - 1, "{id:?}");
                }
            }
        }
    }

    fn numbers(segs: &[Segment]) -> Vec<(i32, i32)> {
        segs.iter()
            .filter_map(|s| match s {
                Segment::Number { shown, base } => Some((*shown, *base)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn all_enemy_cards_say_so() {
        assert_eq!(
            CardId::Gale.def().description(),
            "Deal 4 damage to ALL enemies."
        );
        // Single-target and self cards don't.
        assert!(!CardId::Cut.def().description().contains("ALL"));
        assert!(!CardId::Shroud.def().description().contains("ALL"));
    }

    #[test]
    fn strength_raises_and_weak_lowers_the_shown_damage() {
        let cut = CardId::Cut.def();
        let mut strong = Statuses::default();
        strong.add(Status::Strength, 3);
        assert_eq!(numbers(&cut.segments(&strong, None)), vec![(9, 6)]);
        let mut weak = Statuses::default();
        weak.add(Status::Weak, 1);
        assert_eq!(numbers(&cut.segments(&weak, None)), vec![(4, 6)]);
        assert_eq!(
            numbers(&cut.segments(&Statuses::default(), None)),
            vec![(6, 6)]
        );
    }

    #[test]
    fn a_vulnerable_target_raises_the_shown_damage() {
        let cut = CardId::Cut.def();
        let mut vuln = Statuses::default();
        vuln.add(Status::Vulnerable, 1);
        let me = Statuses::default();
        assert_eq!(numbers(&cut.segments(&me, Some(&vuln))), vec![(9, 6)]);
        // Without a target in mind, vulnerability isn't known.
        assert_eq!(numbers(&cut.segments(&me, None)), vec![(6, 6)]);
    }

    #[test]
    fn dexterity_and_frail_change_the_shown_block() {
        let shroud = CardId::Shroud.def();
        let mut dex = Statuses::default();
        dex.add(Status::Dexterity, 2);
        assert_eq!(numbers(&shroud.segments(&dex, None)), vec![(7, 5)]);
        let mut frail = Statuses::default();
        frail.add(Status::Frail, 1);
        assert_eq!(numbers(&shroud.segments(&frail, None)), vec![(3, 5)]);
    }

    #[test]
    fn segments_and_description_agree() {
        for id in CardId::ALL {
            let def = id.def();
            let from_segments: String = def
                .segments(&Statuses::default(), None)
                .iter()
                .map(|s| match s {
                    Segment::Text(t) => t.clone(),
                    Segment::Number { shown, .. } => shown.to_string(),
                })
                .collect();
            assert_eq!(from_segments, def.description(), "{id:?}");
            // Plain text, no stray double spaces.
            assert!(!def.description().contains("  "), "{id:?}");
        }
    }

    #[test]
    fn only_damage_and_block_numbers_are_adjustable() {
        for id in CardId::ALL {
            let def = id.def();
            let expected = def
                .effects
                .iter()
                .filter(|e| matches!(e, Effect::Damage { .. } | Effect::Block(_)))
                .count();
            assert_eq!(
                numbers(&def.segments(&Statuses::default(), None)).len(),
                expected,
                "{id:?}"
            );
        }
    }

    #[test]
    fn damage_preview() {
        let cut = CardId::Cut.def();
        let me = Statuses::default();
        let mut vuln = Statuses::default();
        vuln.add(Status::Vulnerable, 1);
        assert_eq!(cut.damage_preview(&me, &vuln), Some((9, 6, 1)));
        assert_eq!(
            CardId::Flurry.def().damage_preview(&me, &vuln),
            Some((4, 3, 3))
        );
        assert_eq!(CardId::Shroud.def().damage_preview(&me, &vuln), None);
    }

    #[test]
    fn descriptions() {
        assert_eq!(CardId::Cut.def().description(), "Deal 6 damage.");
        assert_eq!(CardId::Flurry.def().description(), "Deal 3 damage 3 times.");
        assert_eq!(CardId::Siphon.def().description(), "Draw 2. Exhaust.");
        assert_eq!(
            CardId::Sting.def().description(),
            "Deal 3 damage. Apply 1 Weak."
        );
    }
}
