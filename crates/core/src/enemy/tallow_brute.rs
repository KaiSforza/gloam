use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct TallowBrute;

impl EnemySpec for TallowBrute {
    fn kind(&self) -> EnemyKind {
        EnemyKind::TallowBrute
    }
    fn name(&self) -> &'static str {
        "Tallow Brute"
    }
    fn blurb(&self) -> &'static str {
        "Cleaves hard, and roars every third turn to grow stronger."
    }
    fn hp_range(&self) -> (i32, i32) {
        (38, 44)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╭─────────────╮",
            " ╱▒▒╲─╮▒▒▒▒▒╭─╱▒▒╲",
            " │▒▒▒◉╲▒▒▒▒▒╱◉▒▒▒│",
            " │▒╰─╮▒▒   ▒▒╭─╯▒│",
            "╭┤░▒▒╰╮▒▒▒▒▒╭╯▒▒░├╮",
            "╰╯ ╰╯ ╰─────╯ ╰╯ ╰╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::BruteCleave, EnemyMove::BruteRoar]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::BruteCleave => "Cleave",
            EnemyMove::BruteRoar => "Roar",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::BruteCleave => vec![Attack {
                damage: 11,
                hits: 1,
            }],
            EnemyMove::BruteRoar => vec![
                Block(8),
                Buff {
                    status: Status::Strength,
                    amount: 1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(40) {
            BruteRoar
        } else {
            BruteCleave
        }
    }
    fn next_move(&self, _prev: EnemyMove, ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if ctx.turns % 3 == 2 {
            BruteRoar
        } else {
            BruteCleave
        }
    }
}
