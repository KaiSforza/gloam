use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct GravelGhoul;

pub const CLAW: EnemyMove = EnemyMove::new(EnemyKind::GravelGhoul, 0);
pub const GORGE: EnemyMove = EnemyMove::new(EnemyKind::GravelGhoul, 1);

impl EnemySpec for GravelGhoul {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GravelGhoul
    }
    fn name(&self) -> &'static str {
        "Gravel Ghoul"
    }
    fn blurb(&self) -> &'static str {
        "Claws, then gorges to grow stronger behind a little Block."
    }
    fn hp_range(&self) -> (i32, i32) {
        (42, 48)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "       ╔═════════╗",
            "       ║▒░╱▓▒░▓▓▒║",
            "       ║░▓▓▒○▒▓▒░║",
            " ╔═════╣▒▓▒░▓▓▒○▒║",
            " ║◉░◉░░║▓▒░▒▓▒░▓▓║╲",
            " ║▓▓▓▓▓║▒░▓▓▒╲▒▓▒║ ╲",
            " ║▒▓▒▓▒║░▒▓▒░▓▓▒░║  ╲",
            " ╚═╦═══╩═══╦══╦══╝   ╲",
            "   ║       ║  ║       ╲",
            "   ╵       ╵  ╵      ▒▒",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Claw", |s| {
                s.damage(10, 1);
            }),
            MoveDef::new("Gorge", |s| {
                s.apply_self(Status::Strength, 1).block(6);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        CLAW
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            GORGE => CLAW,
            _ => {
                if rng.chance(35) {
                    GORGE
                } else {
                    CLAW
                }
            }
        }
    }
}
