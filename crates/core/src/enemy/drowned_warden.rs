use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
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
        (84, 92)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╭─────────────╮",
            "  ╱▓▓▓╲──╮ ╭──╱▓▓▓╲",
            " │▓▓▓◉▓▓▓╲│╱▓▓▓◉▓▓▓│",
            "◂┤▓▓▒▒▓▓▓ ┼ ▓▓▓▒▒▓▓├▸",
            "◂┤▓▓▓▓▓▓▓╲┴╱▓▓▓▓▓▓▓├▸",
            " ╰╮ ╲╷╱▓▓▓▓▓▓▓╲╷╱ ╭╯",
            "  ╰╴ ╵ ╰─────╯ ╵ ╶╯",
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::WardenGuard => {
                s.block(10).apply_self(Status::Thorns, 1);
            }
            EnemyMove::WardenSmash => {
                s.damage(15, 1);
            }
            _ => {}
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
