use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct WakeMourner;

impl EnemySpec for WakeMourner {
    fn kind(&self) -> EnemyKind {
        EnemyKind::WakeMourner
    }
    fn name(&self) -> &'static str {
        "Wake Mourner"
    }
    fn blurb(&self) -> &'static str {
        "Wails to strengthen its allies and weaken you, then strikes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (28, 32)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╭────╮   ",
            "  ╱▒▒▒▒▒▒╲  ",
            "  │ ◉  ◉ │  ",
            "  │ ◦  ◦ │  ",
            " ╱▒▒▒▒▒▒▒▒╲ ",
            " ╰╲╱╲╱╲╱╲╱╯ ",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::MournerWail, EnemyMove::MournerStrike]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::MournerWail => "Wail",
            EnemyMove::MournerStrike => "Strike",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::MournerWail => vec![
                BuffAllies {
                    status: Status::Strength,
                    amount: 2,
                },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::MournerStrike => vec![Attack { damage: 8, hits: 1 }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::MournerWail
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            MournerWail => MournerStrike,
            _ => {
                if rng.chance(35) {
                    MournerWail
                } else {
                    MournerStrike
                }
            }
        }
    }
}
