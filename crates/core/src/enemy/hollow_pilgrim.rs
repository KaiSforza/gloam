use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct HollowPilgrim;

pub const CHANT: EnemyMove = EnemyMove::new(EnemyKind::HollowPilgrim, 0);
pub const STRIKE: EnemyMove = EnemyMove::new(EnemyKind::HollowPilgrim, 1);

impl EnemySpec for HollowPilgrim {
    fn kind(&self) -> EnemyKind {
        EnemyKind::HollowPilgrim
    }
    fn name(&self) -> &'static str {
        "Hollow Pilgrim"
    }
    fn blurb(&self) -> &'static str {
        "Chants once, then gains Strength every turn."
    }
    fn hp_range(&self) -> (i32, i32) {
        (36, 42)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            " ◇   ╭────╮",
            " ╷   │╲░░╱│",
            " │   │░◉◉░│   ◦",
            " │   │▼▲▼▲│",
            " │ ╭─┴────┴─╮  ·",
            " │ │▒▒░░▒░░▒│",
            " ├─┤░░▒◌░░▒░│ ◦",
            " │ │░▒░░▒▒░░│",
            " │ │▒░░▒░░▒▒│",
            " │ ╰─┬────┬─╯",
            " ╵  ╶╯   ╶╯",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Chant", |s| {
                s.apply_self(Status::Ritual, 1);
            }),
            MoveDef::new("Strike", |s| {
                s.damage(4, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        CHANT
    }
    fn next_move(&self, _prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        STRIKE
    }
}
