use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct TallowBrute;

pub const CLEAVE: EnemyMove = EnemyMove::new(EnemyKind::TallowBrute, 0);
pub const ROAR: EnemyMove = EnemyMove::new(EnemyKind::TallowBrute, 1);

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
            "    ╭───╮         ▲",
            "    │╲░╱│        ╭─╮",
            "    │◉░◉│        │▒│",
            "    │▼▲▼│        ╰┬╯",
            "  ╭─┴───┴─────────┴─╮",
            "  │░▒░▒░░▒▒░░▒░▒░░▒▒│",
            "  │░▒▒╌╌╌╌╌╌╌╌·░░▒░▒│",
            "  │▒░▒░░▒▒◦░▒░▒░░▒▒░│",
            "  │▒▒░░▒░▒░░▒▒░░▒░▒░│",
            "  ╰──┬──────────┬───╯",
            "     ╵          ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Cleave", |s| {
                s.damage(11, 1);
            }),
            MoveDef::new("Roar", |s| {
                s.block(8).apply_self(Status::Strength, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(40) { ROAR } else { CLEAVE }
    }
    fn next_move(&self, _prev: EnemyMove, ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        if ctx.turns % 3 == 2 { ROAR } else { CLEAVE }
    }
}
