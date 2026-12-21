use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;

pub struct Sporeling;

pub const NIBBLE: EnemyMove = EnemyMove::new(EnemyKind::Sporeling, 0);

impl EnemySpec for Sporeling {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Sporeling
    }
    fn name(&self) -> &'static str {
        "Sporeling"
    }
    fn blurb(&self) -> &'static str {
        "A scrap of spore. Nibbles."
    }
    fn hp_range(&self) -> (i32, i32) {
        (4, 6)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "◦  ╭────╮",
            "   │◉◉▒▒│ ◌",
            "   │▼▲▼▲│",
            "   ╰┬──┬╯  ·",
            "    ╵  ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[MoveDef::new("Nibble", |s| {
            s.damage(3, 1);
        })];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        NIBBLE
    }
    fn next_move(&self, _prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        NIBBLE
    }
}
