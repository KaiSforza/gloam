use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct CandleWraith;

impl EnemySpec for CandleWraith {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CandleWraith
    }
    fn name(&self) -> &'static str {
        "Candle Wraith"
    }
    fn blurb(&self) -> &'static str {
        "Hexes you frail behind a shield, then rakes twice."
    }
    fn hp_range(&self) -> (i32, i32) {
        (18, 22)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "     ╷",
            "    ╱█╲",
            "   ╭───╮",
            " ╭─╯░◉░╰─╮",
            "╱░▒░╭─╮░▒░╲",
            "╰╌╮░╵ ╵░╭╌╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::WraithHex, EnemyMove::WraithRake]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::WraithHex => "Hex",
            EnemyMove::WraithRake => "Rake",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::WraithHex => {
                s.block(4).apply(Status::Frail, 1);
            }
            EnemyMove::WraithRake => {
                s.damage(3, 2);
            }
            _ => {}
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(50) {
            WraithHex
        } else {
            WraithRake
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == WraithHex || rng.chance(45) {
            WraithRake
        } else {
            WraithHex
        }
    }
}
