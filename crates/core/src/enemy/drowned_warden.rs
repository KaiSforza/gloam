use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct DrownedWarden;

impl EnemySpec for DrownedWarden {
    fn kind(&self) -> EnemyKind {
        EnemyKind::DrownedWarden
    }
    fn name(&self) -> &'static str {
        "Drowned Warden"
    }
    fn blurb(&self) -> &'static str {
        "Guards and gains Thorns, then smashes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (92, 100)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ╭────────────╮",
            "   ╱▓▓▓▓▓▓▓▓▓▓▓▓▓▓╲",
            "  │▓▓▓ ◉▓▓▓▓▓▓◉ ▓▓▓│",
            "  │▓▓▓▓▓▓╲╱╲╱▓▓▓▓▓▓│",
            "  │▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓│",
            " ╭┤▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓├╮",
            " ╰╯ ╵ ╵  ╵  ╵  ╵ ╵ ╰╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::WardenGuard, EnemyMove::WardenSmash]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::WardenGuard => "Guard",
            EnemyMove::WardenSmash => "Smash",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::WardenGuard => vec![
                Block(10),
                Buff {
                    status: Status::Thorns,
                    amount: 1,
                },
            ],
            EnemyMove::WardenSmash => vec![Attack {
                damage: 15,
                hits: 1,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        WardenGuard
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == WardenGuard {
            WardenSmash
        } else {
            WardenGuard
        }
    }
}
