use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct CandleWraith;

pub const HEX: EnemyMove = EnemyMove::new(EnemyKind::CandleWraith, 0);
pub const RAKE: EnemyMove = EnemyMove::new(EnemyKind::CandleWraith, 1);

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
            "      ╱╲",
            "     ╱▒╷╲",
            "    ╭──┴───╮",
            "    │╲░░╱▒▒│",
            "    │◉░◉▒░▒│",
            "    │▼▲▼▲░▒├──╮",
            "    │░░░▒░░│  │",
            "    │░░░░▒░│  ╵",
            "    │░░░░░▒│",
            "    ╰┬─┬─┬─╯",
            "  ░▒░╵▒╵░╵░░▒░░",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Hex", |s| {
                s.block(4).apply(Status::Frail, 1);
            }),
            MoveDef::new("Rake", |s| {
                s.damage(3, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(50) { HEX } else { RAKE }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == HEX || rng.chance(45) {
            RAKE
        } else {
            HEX
        }
    }
}
