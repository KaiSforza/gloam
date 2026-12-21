use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct HollowPenitent;

pub const VOW: EnemyMove = EnemyMove::new(EnemyKind::HollowPenitent, 0);
pub const STRIKE: EnemyMove = EnemyMove::new(EnemyKind::HollowPenitent, 1);

impl EnemySpec for HollowPenitent {
    fn kind(&self) -> EnemyKind {
        EnemyKind::HollowPenitent
    }
    fn name(&self) -> &'static str {
        "Hollow Penitent"
    }
    fn blurb(&self) -> &'static str {
        "Takes a vow that grows its Strength every turn, then strikes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (34, 40)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "        ╱╲",
            "       ╱░▓╲",
            "      ╱◉░◉░╲",
            "     ╱▓▓▓▓▓▓╲",
            "     ║▒░▓░▒░║",
            "     ║░▓⌬▒░▓║ ◌",
            "     ║╌╌╌╌╌╌║ ╷",
            "     ║▒▒░▓░▒╠═╝",
            "     ║▒░▓▒▒░║",
            "     ╚═╴ ╶══╝",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Vow", |s| {
                s.apply_self(Status::Ritual, 1);
            }),
            MoveDef::new("Strike", |s| {
                s.damage(8, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        VOW
    }
    fn next_move(&self, _prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        STRIKE
    }
}
