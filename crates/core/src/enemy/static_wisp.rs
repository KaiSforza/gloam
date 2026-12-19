use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct StaticWisp;

impl EnemySpec for StaticWisp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::StaticWisp
    }
    fn name(&self) -> &'static str {
        "Static Wisp"
    }
    fn blurb(&self) -> &'static str {
        "Charges to harden and empower its allies, then zaps twice."
    }
    fn hp_range(&self) -> (i32, i32) {
        (22, 26)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ϟ     ϟ",
            "  ╭─────╮",
            "╭─╯◉   ◉╰─╮",
            "╰╮░▒▒▒▒▒░╭╯",
            " ╰╌╴   ╶╌╯",
            "   ·   ·",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::StaticCharge, EnemyMove::StaticZap]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::StaticCharge => "Charge",
            EnemyMove::StaticZap => "Zap",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::StaticCharge => vec![
                Block(6),
                BuffAllies {
                    status: Status::Strength,
                    amount: 2,
                },
            ],
            EnemyMove::StaticZap => vec![Attack { damage: 5, hits: 2 }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::StaticCharge
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            StaticCharge => StaticZap,
            _ => {
                if rng.chance(35) {
                    StaticCharge
                } else {
                    StaticZap
                }
            }
        }
    }
}
