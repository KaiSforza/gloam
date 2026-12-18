use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct OssuaryKnight;

impl EnemySpec for OssuaryKnight {
    fn kind(&self) -> EnemyKind {
        EnemyKind::OssuaryKnight
    }
    fn name(&self) -> &'static str {
        "Ossuary Knight"
    }
    fn blurb(&self) -> &'static str {
        "Elite: raises a shield and grows stronger, then cleaves and flurries."
    }
    fn hp_range(&self) -> (i32, i32) {
        (100, 110)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "     ╭────╮     ",
            "    ╱▒◉▒▒◉▒╲    ",
            "    │▒╲╱╲╱▒│    ",
            "  ╭─┴──────┴─╮  ",
            "  │▓▓▓▓▓▓▓▓▓▓│  ",
            "  ╰╮▓▓▓▓▓▓▓▓╭╯  ",
            "   ╵╵╵    ╵╵╵   ",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::KnightGuard,
            EnemyMove::KnightCleave,
            EnemyMove::KnightFlurry,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::KnightGuard => "Raise Shield",
            EnemyMove::KnightCleave => "Cleave",
            EnemyMove::KnightFlurry => "Flurry",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::KnightGuard => vec![
                Block(16),
                Buff {
                    status: Status::Strength,
                    amount: 2,
                },
            ],
            EnemyMove::KnightCleave => vec![Attack {
                damage: 18,
                hits: 1,
            }],
            EnemyMove::KnightFlurry => vec![Attack { damage: 6, hits: 3 }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::KnightGuard
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            KnightGuard => KnightCleave,
            KnightCleave => KnightFlurry,
            _ => KnightGuard,
        }
    }
}
