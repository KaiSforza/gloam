use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct WakeMourner;

pub const WAIL: EnemyMove = EnemyMove::new(EnemyKind::WakeMourner, 0);
pub const STRIKE: EnemyMove = EnemyMove::new(EnemyKind::WakeMourner, 1);

impl EnemySpec for WakeMourner {
    fn kind(&self) -> EnemyKind {
        EnemyKind::WakeMourner
    }
    fn name(&self) -> &'static str {
        "Wake Mourner"
    }
    fn blurb(&self) -> &'static str {
        "Wails to strengthen its allies and weaken you, then strikes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (28, 32)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "      ╔════╗",
            "      ║◉░░◉║",
            "      ║·▼▼·║",
            "      ╚╦╦╦╦╝",
            "       ║║║║",
            "     ╔═╩╩╩╩═════════╗",
            "╔════╣▓▓░▓▒▓░▒▓▓░▓▒▓║ ◌",
            "║▒◯░▒║▓░▒▓▓░▓▒▓░▒▓▓░║",
            "╚════╣░▓▒▓░▒▓▓░▓▒▓░▒║ ◦",
            "     ║▒▓▓░▓▒▓░▒▓▓░▓▒║",
            "     ╚══╴ ╶══╴ ╶════╝",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Wail", |s| {
                s.apply_allies(Status::Strength, 1).apply(Status::Weak, 1);
            }),
            MoveDef::new("Strike", |s| {
                s.damage(8, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        WAIL
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            WAIL => STRIKE,
            _ => {
                if rng.chance(35) {
                    WAIL
                } else {
                    STRIKE
                }
            }
        }
    }
}
