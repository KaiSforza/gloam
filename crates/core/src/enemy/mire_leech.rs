use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct MireLeech;

pub const BITE: EnemyMove = EnemyMove::new(EnemyKind::MireLeech, 0);
pub const LATCH: EnemyMove = EnemyMove::new(EnemyKind::MireLeech, 1);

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
            " ◌╲",
            "   ╲",
            "    ╭───────────┬───┬───╮",
            "    │╲▒░▒▒╱▒░░▒▒│▒░▒│░░▒│",
            "    │░◉░░◉▒░▒░▒▒│░▒░│▒░▒│",
            "    │▼▲▼▲▼▲░░▒░▒│░▒░│▒▒░│",
            "    ╰─┬──┬────┬─┴─┬─┴─┬─╯",
            "      ╵  ╵    ╵   ╵   ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Bite", |s| {
                s.damage(5, 1);
            }),
            MoveDef::new("Latch", |s| {
                s.damage(2, 1).apply(Status::Weak, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(65) { BITE } else { LATCH }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == LATCH || rng.chance(65) {
            BITE
        } else {
            LATCH
        }
    }
}
