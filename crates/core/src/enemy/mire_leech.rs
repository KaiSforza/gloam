use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct MireLeech;

impl EnemySpec for MireLeech {
    fn kind(&self) -> EnemyKind {
        EnemyKind::MireLeech
    }
    fn name(&self) -> &'static str {
        "Mire Leech"
    }
    fn blurb(&self) -> &'static str {
        "Bites, and latches on to weaken you."
    }
    fn hp_range(&self) -> (i32, i32) {
        (11, 15)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "     ╭────────╮",
            "    ╱ ◉     ◉  ╲╌╌",
            "   │    ╰───╯   │",
            "    ╲╱╲╱╲╱╲╱╲╱╲╱",
            "     ╰╯╰╯╰╯╰╯",
            "",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::LeechBite, EnemyMove::LeechLatch]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::LeechBite => "Bite",
            EnemyMove::LeechLatch => "Latch",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::LeechBite => vec![Attack { damage: 5, hits: 1 }],
            EnemyMove::LeechLatch => vec![
                Attack { damage: 2, hits: 1 },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(65) {
            LeechBite
        } else {
            LeechLatch
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == LeechLatch || rng.chance(65) {
            LeechBite
        } else {
            LeechLatch
        }
    }
}
