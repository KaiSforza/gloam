use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct SootHag;

impl EnemySpec for SootHag {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SootHag
    }
    fn name(&self) -> &'static str {
        "Soot Hag"
    }
    fn blurb(&self) -> &'static str {
        "Hexes you with Poison and Weak, then claws."
    }
    fn hp_range(&self) -> (i32, i32) {
        (44, 50)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ╱╲  ·",
            "   ╱▓▓╲",
            " ╭─╯▓▓╰──╮",
            " │▓▓◉▓▓▓▓│",
            "╱▓▒▓▓▒▓▒▓├╴",
            "╰╌╴ ╲▒╱ ╶╯",
            "  ·   ·",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::HagHex, EnemyMove::HagClaw]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::HagHex => "Hex",
            EnemyMove::HagClaw => "Claw",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::HagHex => vec![
                Debuff {
                    status: Status::Poison,
                    amount: 4,
                },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::HagClaw => vec![Attack {
                damage: 12,
                hits: 1,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::HagHex
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            HagHex => HagClaw,
            _ => {
                if rng.chance(35) {
                    HagHex
                } else {
                    HagClaw
                }
            }
        }
    }
}
