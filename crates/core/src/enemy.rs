//! Enemies, their moves and how they choose between them.

use crate::seed::Rng;
use crate::status::{Status, Statuses};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    MireLeech,
    BogWisp,
    RotHound,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyMove {
    LeechBite,
    LeechLatch,
    WispFlicker,
    WispZap,
    HoundLunge,
    HoundHowl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveAction {
    Attack {
        damage: i32,
        hits: u32,
    },
    Block(i32),
    /// Apply a status to the player.
    Debuff {
        status: Status,
        amount: i32,
    },
    /// Apply a status to the enemy itself.
    Buff {
        status: Status,
        amount: i32,
    },
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 3] = [
        EnemyKind::MireLeech,
        EnemyKind::BogWisp,
        EnemyKind::RotHound,
    ];

    /// Every move this enemy can use.
    pub fn moves(self) -> &'static [EnemyMove] {
        match self {
            EnemyKind::MireLeech => &[EnemyMove::LeechBite, EnemyMove::LeechLatch],
            EnemyKind::BogWisp => &[EnemyMove::WispFlicker, EnemyMove::WispZap],
            EnemyKind::RotHound => &[EnemyMove::HoundLunge, EnemyMove::HoundHowl],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::MireLeech => "Mire Leech",
            EnemyKind::BogWisp => "Bog Wisp",
            EnemyKind::RotHound => "Rot Hound",
        }
    }

    /// Inclusive starting HP range.
    pub fn hp_range(self) -> (i32, i32) {
        match self {
            EnemyKind::MireLeech => (11, 15),
            EnemyKind::BogWisp => (8, 11),
            EnemyKind::RotHound => (28, 32),
        }
    }

    pub fn first_move(self, rng: &mut Rng) -> EnemyMove {
        match self {
            EnemyKind::MireLeech => {
                if rng.chance(65) {
                    EnemyMove::LeechBite
                } else {
                    EnemyMove::LeechLatch
                }
            }
            EnemyKind::BogWisp => {
                if rng.chance(50) {
                    EnemyMove::WispFlicker
                } else {
                    EnemyMove::WispZap
                }
            }
            EnemyKind::RotHound => {
                if rng.chance(70) {
                    EnemyMove::HoundLunge
                } else {
                    EnemyMove::HoundHowl
                }
            }
        }
    }

    /// Choose the move after `prev`.
    pub fn next_move(self, prev: EnemyMove, rng: &mut Rng) -> EnemyMove {
        match self {
            EnemyKind::MireLeech => {
                if prev == EnemyMove::LeechLatch || rng.chance(65) {
                    EnemyMove::LeechBite
                } else {
                    EnemyMove::LeechLatch
                }
            }
            EnemyKind::BogWisp => {
                if prev == EnemyMove::WispFlicker || rng.chance(50) {
                    EnemyMove::WispZap
                } else {
                    EnemyMove::WispFlicker
                }
            }
            EnemyKind::RotHound => {
                if prev == EnemyMove::HoundHowl || !rng.chance(40) {
                    EnemyMove::HoundLunge
                } else {
                    EnemyMove::HoundHowl
                }
            }
        }
    }
}

impl EnemyMove {
    pub fn name(self) -> &'static str {
        match self {
            EnemyMove::LeechBite => "Bite",
            EnemyMove::LeechLatch => "Latch",
            EnemyMove::WispFlicker => "Flicker",
            EnemyMove::WispZap => "Zap",
            EnemyMove::HoundLunge => "Lunge",
            EnemyMove::HoundHowl => "Howl",
        }
    }

    pub fn actions(self) -> Vec<MoveAction> {
        use MoveAction::*;
        match self {
            EnemyMove::LeechBite => vec![Attack { damage: 5, hits: 1 }],
            EnemyMove::LeechLatch => vec![
                Attack { damage: 2, hits: 1 },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::WispFlicker => vec![Block(6)],
            EnemyMove::WispZap => vec![Attack { damage: 4, hits: 1 }],
            EnemyMove::HoundLunge => vec![Attack { damage: 3, hits: 2 }],
            EnemyMove::HoundHowl => vec![
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
                Buff {
                    status: Status::Strength,
                    amount: 1,
                },
            ],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    pub statuses: Statuses,
    /// The move this enemy will make on its next turn.
    pub intent: EnemyMove,
}

impl Enemy {
    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    const KINDS: [EnemyKind; 3] = EnemyKind::ALL;

    #[test]
    fn every_move_is_listed_for_exactly_one_kind() {
        let all = [
            EnemyMove::LeechBite,
            EnemyMove::LeechLatch,
            EnemyMove::WispFlicker,
            EnemyMove::WispZap,
            EnemyMove::HoundLunge,
            EnemyMove::HoundHowl,
        ];
        for mv in all {
            let owners = KINDS.iter().filter(|k| k.moves().contains(&mv)).count();
            assert_eq!(owners, 1, "{mv:?}");
        }
    }

    #[test]
    fn moves_belong_to_their_kind() {
        let mut rng = Seed::from_bits(1).stream(Stream::EnemyAi);
        for kind in KINDS {
            let mut mv = kind.first_move(&mut rng);
            for _ in 0..200 {
                assert!(
                    !mv.name().is_empty() && !mv.actions().is_empty(),
                    "{kind:?} {mv:?}"
                );
                assert!(kind.moves().contains(&mv), "{kind:?} chose {mv:?}");
                mv = kind.next_move(mv, &mut rng);
            }
        }
    }

    #[test]
    fn leech_never_latches_twice_in_a_row() {
        let mut rng = Seed::from_bits(9).stream(Stream::EnemyAi);
        let mut prev = EnemyKind::MireLeech.first_move(&mut rng);
        for _ in 0..500 {
            let next = EnemyKind::MireLeech.next_move(prev, &mut rng);
            assert!(!(prev == EnemyMove::LeechLatch && next == EnemyMove::LeechLatch));
            prev = next;
        }
    }
}
