//! Card definitions. Each card is data: a cost and a list of [`Effect`]s.

use crate::status::Status;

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

impl CardDef {
    /// Rules text generated from the effects, so text and behaviour can't drift.
    pub fn description(&self) -> String {
        let mut parts: Vec<String> = self
            .effects
            .iter()
            .map(|e| match *e {
                Effect::Damage { amount, hits: 1 } => format!("Deal {amount} damage."),
                Effect::Damage { amount, hits } => {
                    format!("Deal {amount} damage {hits} times.")
                }
                Effect::Block(n) => format!("Gain {n} Block."),
                Effect::Apply { status, amount } => {
                    format!("Apply {amount} {}.", status.name())
                }
                Effect::ApplySelf { status, amount } => {
                    format!("Gain {amount} {}.", status.name())
                }
                Effect::Draw(n) => format!("Draw {n}."),
                Effect::Energy(n) => format!("Gain {n} Energy."),
                Effect::Discard(n) => format!("Discard {n}."),
            })
            .collect();
        if self.exhaust {
            parts.push("Exhaust.".into());
        }
        parts.join(" ")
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
