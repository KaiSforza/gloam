use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct DrownedWarden;

pub const GUARD: EnemyMove = EnemyMove::new(EnemyKind::DrownedWarden, 0);
pub const SMASH: EnemyMove = EnemyMove::new(EnemyKind::DrownedWarden, 1);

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
            "  ╱    ◦    ╲",
            "   ╭───────╮",
            "   │╲▒▓▒░░╱│",
            "   │░▒◉░◉░▒│      ▲ ▲ ▲",
            "   │░▼▲▼▲▼▒│    ╭───────╮",
            " ╭─┴───────┴──╮ │░▒▓░▒░▒│",
            "◦│░▒▓▒░░▒▓░▒░▒│ │░▒▓▒░░▒│",
            " │░▒▓░▒░▒▓▒░░▒├─┤░▒▓⌬▒░▒│",
            " │░▒▓╌╌╌╌╌╌╌╌▒│ │░▒▓▒░░▒│",
            "◦│░▒▓░▒░▒▓▒░░▒│ ╰╮▒░▒░▒╭╯",
            " │░▒▓▒░░▒▓░▒░▒│  ╰─────╯",
            " │░▒▓░▒░▒▓▒░░▒│",
            " ╰─┬────────┬─╯",
            "   │        │    ◦",
            "   ╵        ╵       ░▒░░▒░",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Guard", |s| {
                s.block(10).apply_self(Status::Thorns, 1);
            }),
            MoveDef::new("Smash", |s| {
                s.damage(15, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        GUARD
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        if prev == GUARD { SMASH } else { GUARD }
    }
}
