use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct TombWight;

pub const DRAIN: EnemyMove = EnemyMove::new(EnemyKind::TombWight, 0);
pub const CHILL: EnemyMove = EnemyMove::new(EnemyKind::TombWight, 1);

impl EnemySpec for TombWight {
    fn kind(&self) -> EnemyKind {
        EnemyKind::TombWight
    }
    fn name(&self) -> &'static str {
        "Tomb Wight"
    }
    fn blurb(&self) -> &'static str {
        "Drains your Strength with every blow, or chills you Vulnerable."
    }
    fn hp_range(&self) -> (i32, i32) {
        (36, 42)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ▄▀▄▀▄▀",
            "    ╔════╗",
            "    ║◉░░◉║  ·",
            "    ║░▼▼░║",
            "    ╚╦╦╦╦╝    ◌",
            "     ║║║║",
            "   ╔═╩╩╩╩═══╗",
            "   ║▒░▓▒▒░▒▓║ ◦",
            "╶══╣░▒▓▒░▓▒▒║",
            "   ║▓▒▒░⌬▓▒░║",
            "   ╚═╴ ╶═╴ ╶╝",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Drain", |s| {
                s.damage(7, 1).apply(Status::Strength, -1);
            }),
            MoveDef::new("Grave Chill", |s| {
                s.apply(Status::Vulnerable, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        CHILL
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            CHILL => DRAIN,
            _ => {
                if rng.chance(30) {
                    CHILL
                } else {
                    DRAIN
                }
            }
        }
    }
}
