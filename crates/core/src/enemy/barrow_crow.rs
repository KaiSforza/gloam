use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct BarrowCrow;

pub const PECK: EnemyMove = EnemyMove::new(EnemyKind::BarrowCrow, 0);
pub const CAW: EnemyMove = EnemyMove::new(EnemyKind::BarrowCrow, 1);

impl EnemySpec for BarrowCrow {
    fn kind(&self) -> EnemyKind {
        EnemyKind::BarrowCrow
    }
    fn name(&self) -> &'static str {
        "Barrow Crow"
    }
    fn blurb(&self) -> &'static str {
        "Pecks twice, or caws to strengthen its flock and weaken you."
    }
    fn hp_range(&self) -> (i32, i32) {
        (24, 28)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "         ◦",
            "   ╔═══╗",
            "◂▓▓║░◉░╚════════╗",
            "   ║▓▓▒▓▓╲╲╲╲▓▒▓║▓╲",
            "   ║░·▓▓▓▒╲╲╲╲▓▓║╲▓╲",
            "   ║▒▓▓░▒▓▓▓▒▓▓░║ ╲▓",
            "   ╚═══╦═══╦════╝  ╲╲",
            "   ╔═══╩═══╩════╗",
            "   ╚════════════╝",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Peck", |s| {
                s.damage(4, 2);
            }),
            MoveDef::new("Caw", |s| {
                s.apply_allies(Status::Strength, 1).apply(Status::Weak, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        PECK
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            CAW => PECK,
            _ => {
                if rng.chance(35) {
                    CAW
                } else {
                    PECK
                }
            }
        }
    }
}
