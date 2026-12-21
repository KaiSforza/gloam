use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct Pallbearer;

pub const DIRGE: EnemyMove = EnemyMove::new(EnemyKind::Pallbearer, 0);
pub const HEAVE: EnemyMove = EnemyMove::new(EnemyKind::Pallbearer, 1);

impl EnemySpec for Pallbearer {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Pallbearer
    }
    fn name(&self) -> &'static str {
        "Pallbearer"
    }
    fn blurb(&self) -> &'static str {
        "Elite (two of them): sings a dirge to harden and empower its partner, then heaves."
    }
    fn hp_range(&self) -> (i32, i32) {
        (52, 58)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "",
            "               ╔══╗",
            "              ╔╝▒▒╚╗",
            " ╔════╗       ║▒▒▒▒║",
            " ║◉░░◉║       ║▒▒▒▒║",
            " ║░▼▼░║       ║▒⌬▒▒║",
            " ╚╦╦╦╦╝       ║▒▒▒▒║",
            "  ║║║║        ║▒▒▒▒║",
            "╔═╩╩╩╩═══════╗║▒▒▒▒║",
            "║▒▓▓░▓▒▓░▒▓▓░╠╩╗▒▒╔╝",
            "║▒▓░▒▓╱░▓▒▓░▒║ ╚══╝",
            "║▓░▓▒▓░▒▓╱░▓▒║",
            "║░▒▓▓░▓▒▓░▒▓▓║",
            "╚═╦══╦═══════╝",
            "  ╵  ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Dirge", |s| {
                s.block(8).apply_allies(Status::Strength, 1);
            }),
            MoveDef::new("Heave", |s| {
                s.damage(14, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        DIRGE
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            DIRGE => HEAVE,
            _ => {
                if rng.chance(40) {
                    DIRGE
                } else {
                    HEAVE
                }
            }
        }
    }
}
