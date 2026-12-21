use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct ShroudWidow;

pub const WEB: EnemyMove = EnemyMove::new(EnemyKind::ShroudWidow, 0);
pub const BITE: EnemyMove = EnemyMove::new(EnemyKind::ShroudWidow, 1);

impl EnemySpec for ShroudWidow {
    fn kind(&self) -> EnemyKind {
        EnemyKind::ShroudWidow
    }
    fn name(&self) -> &'static str {
        "Shroud Widow"
    }
    fn blurb(&self) -> &'static str {
        "Spins a web that weakens and frails you, then bites twice."
    }
    fn hp_range(&self) -> (i32, i32) {
        (32, 36)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╔═══════╗",
            "◦ ║◉░◉▒▓░▒║",
            "◌ ║░▼▒▓░▓▒║",
            "  ║·░·░▒▒▓║",
            " ╔╩═══════╩═════╗",
            " ║▓░╱▒▓░▓▒▓░▒▒▓░║",
            " ║░▓▒▓░╱▒▓░▓▒▓░▒║",
            " ║▒▒▓░▓▒⌬░▒▒╱░▓▒║",
            " ║▒▓░╱▒▓░▓▒▓░╱▒▓║",
            " ║▓░▓▒▓░▒▒▓░▓▒▓░║",
            " ╚═══╴ ╶══╴ ╶═══╝",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Spin Web", |s| {
                s.apply(Status::Weak, 2).apply(Status::Frail, 1);
            }),
            MoveDef::new("Bite", |s| {
                s.damage(6, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        WEB
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            WEB => BITE,
            _ => {
                if rng.chance(50) {
                    WEB
                } else {
                    BITE
                }
            }
        }
    }
}
