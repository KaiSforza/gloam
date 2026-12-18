use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct MireMidge;

impl EnemySpec for MireMidge {
    fn kind(&self) -> EnemyKind {
        EnemyKind::MireMidge
    }
    fn name(&self) -> &'static str {
        "Mire Midge"
    }
    fn blurb(&self) -> &'static str {
        "Stings and drones. Always in a cloud."
    }
    fn hp_range(&self) -> (i32, i32) {
        (6, 9)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "",
            "",
            "   ╲╲ ▄▄ ╱╱",
            "   ╲╲▐◉◉▌╱╱",
            "     ╰▒▒╯",
            "      ╵╵",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::MidgeSting, EnemyMove::MidgeDrone]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::MidgeSting => "Sting",
            EnemyMove::MidgeDrone => "Drone",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::MidgeSting => vec![Attack { damage: 3, hits: 1 }],
            EnemyMove::MidgeDrone => vec![Debuff {
                status: Status::Weak,
                amount: 1,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(65) {
            MidgeSting
        } else {
            MidgeDrone
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == MidgeDrone || rng.chance(70) {
            MidgeSting
        } else {
            MidgeDrone
        }
    }
}
