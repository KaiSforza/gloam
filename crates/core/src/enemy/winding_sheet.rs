use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct WindingSheet;

pub const WRAP: EnemyMove = EnemyMove::new(EnemyKind::WindingSheet, 0);
pub const SMOTHER: EnemyMove = EnemyMove::new(EnemyKind::WindingSheet, 1);

impl EnemySpec for WindingSheet {
    fn kind(&self) -> EnemyKind {
        EnemyKind::WindingSheet
    }
    fn name(&self) -> &'static str {
        "Winding Sheet"
    }
    fn blurb(&self) -> &'static str {
        "Wraps you Frail and Weak, then smothers."
    }
    fn hp_range(&self) -> (i32, i32) {
        (26, 30)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╔═══════╗",
            "  ║▓░▒▒░▒▒║",
            "  ║◉░◉▓░▒▒║",
            "  ║▪▪▪▒▒░▓║",
            " ╔╩═══════╩═╗",
            " ║░╲▒░▓╲▒▒░╲║",
            " ║░▒╲░▒▒╲▓░▒║",
            " ║▒░▓╲▒▒░╲▒░║",
            " ║▒░▒▒╲▓░▒╲░║",
            " ╚═╴ ╶══╴ ╶═╝",
            "   ╲    ╱ ·",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Wrap", |s| {
                s.apply(Status::Frail, 2).apply(Status::Weak, 1);
            }),
            MoveDef::new("Smother", |s| {
                s.damage(9, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        WRAP
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            WRAP => SMOTHER,
            _ => {
                if rng.chance(30) {
                    WRAP
                } else {
                    SMOTHER
                }
            }
        }
    }
}
