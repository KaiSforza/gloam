use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct HailWisp;

impl EnemySpec for HailWisp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::HailWisp
    }
    fn name(&self) -> &'static str {
        "Hail Wisp"
    }
    fn blurb(&self) -> &'static str {
        "Chills you frail behind a shield, then pelts three times."
    }
    fn hp_range(&self) -> (i32, i32) {
        (30, 36)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "◦  ◦  ◦  ◦",
            " ╭──────╮ ",
            "╱ ◉░░░░◉ ╲",
            "│░░░░░░░░│",
            "╰╲╱╲╱╲╱╲╱╯",
            " ╵ ╵  ╵ ╵ ",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::HailChill, EnemyMove::HailPelt]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::HailChill => "Chill",
            EnemyMove::HailPelt => "Pelt",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::HailChill => vec![
                Block(8),
                Debuff {
                    status: Status::Frail,
                    amount: 2,
                },
            ],
            EnemyMove::HailPelt => vec![Attack { damage: 4, hits: 3 }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::HailChill
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            HailChill => HailPelt,
            _ => {
                if rng.chance(35) {
                    HailChill
                } else {
                    HailPelt
                }
            }
        }
    }
}
