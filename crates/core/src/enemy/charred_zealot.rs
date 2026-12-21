use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct CharredZealot;

pub const FERVOR: EnemyMove = EnemyMove::new(EnemyKind::CharredZealot, 0);
pub const SMITE: EnemyMove = EnemyMove::new(EnemyKind::CharredZealot, 1);

impl EnemySpec for CharredZealot {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CharredZealot
    }
    fn name(&self) -> &'static str {
        "Charred Zealot"
    }
    fn blurb(&self) -> &'static str {
        "Works itself into a fervour that grows its Strength every turn, then smites."
    }
    fn hp_range(&self) -> (i32, i32) {
        (48, 54)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "✦     ⠒ ⠔    ✦",
            "╻   ┏━━━━┓   ╻",
            "┃   ┃◉░◉░┃   ┃",
            "┃   ┃▓▒░▓┃   ┃",
            "┗━━┳┻━━━━┻┳━━┛",
            "   ┃▒░▓▒✦░┃",
            "   ┃░▒╲▒░▓┃",
            "   ┃▓▒▓╱▒▓┃",
            "   ┃▓▒░▓▒▓┃",
            "   ┗━╸ ╺━━┛",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Fervor", |s| {
                s.apply_self(Status::Ritual, 2);
            }),
            MoveDef::new("Smite", |s| {
                s.damage(9, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        FERVOR
    }
    fn next_move(&self, _prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        SMITE
    }
}
