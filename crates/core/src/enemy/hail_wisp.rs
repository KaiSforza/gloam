use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct HailWisp;

pub const CHILL: EnemyMove = EnemyMove::new(EnemyKind::HailWisp, 0);
pub const PELT: EnemyMove = EnemyMove::new(EnemyKind::HailWisp, 1);

impl EnemySpec for HailWisp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::HailWisp
    }
    fn name(&self) -> &'static str {
        "Hail Wisp"
    }
    fn blurb(&self) -> &'static str {
        "Chills you frail behind a shield, then pelts three times."
    }
    fn hp_range(&self) -> (i32, i32) {
        (30, 36)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "        ╱╲   ·",
            " ◦     ╱▒░╲",
            "      ╱░▒░▒╲",
            "◦ ◌  ╱▓◉░◉▒░╲",
            "     ┃░▓░▒░▒┃ ◌",
            "     ┃▒▓▓▒░░┃",
            "     ┃░▒░▓░▒┃  ◦",
            "     ┗━╸ ╺━━┛",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Chill", |s| {
                s.block(8).apply(Status::Frail, 2);
            }),
            MoveDef::new("Pelt", |s| {
                s.damage(4, 3);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        CHILL
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            CHILL => PELT,
            _ => {
                if rng.chance(35) {
                    CHILL
                } else {
                    PELT
                }
            }
        }
    }
}
