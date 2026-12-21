use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;

pub struct BogWisp;

pub const FLICKER: EnemyMove = EnemyMove::new(EnemyKind::BogWisp, 0);
pub const ZAP: EnemyMove = EnemyMove::new(EnemyKind::BogWisp, 1);

impl EnemySpec for BogWisp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::BogWisp
    }
    fn name(&self) -> &'static str {
        "Bog Wisp"
    }
    fn blurb(&self) -> &'static str {
        "Flickers behind a shield, then zaps."
    }
    fn hp_range(&self) -> (i32, i32) {
        (8, 11)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "              ◦",
            "        ╭╮",
            "       ╭╯╰╮    ◌",
            "      ╭╯  ╰╮",
            "     ╭╯╲░╱▒╰╮",
            "     │◉▒◉░▒░│  ◦",
            "     │▼▲▼▲▒░│",
            "     ╰─┬──┬─╯ ◌",
            "       ╵  ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Flicker", |s| {
                s.block(6);
            }),
            MoveDef::new("Zap", |s| {
                s.damage(4, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(50) { FLICKER } else { ZAP }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == FLICKER || rng.chance(50) {
            ZAP
        } else {
            FLICKER
        }
    }
}
