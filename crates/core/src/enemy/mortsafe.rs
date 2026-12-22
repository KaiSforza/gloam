use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct Mortsafe;

pub const LOCK: EnemyMove = EnemyMove::new(EnemyKind::Mortsafe, 0);
pub const RATTLE: EnemyMove = EnemyMove::new(EnemyKind::Mortsafe, 1);
pub const CRUSH: EnemyMove = EnemyMove::new(EnemyKind::Mortsafe, 2);

impl EnemySpec for Mortsafe {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Mortsafe
    }
    fn name(&self) -> &'static str {
        "The Mortsafe"
    }
    fn blurb(&self) -> &'static str {
        "Elite: an iron grave-cage. It locks, and the next two hits do only 1 damage; then it rattles and crushes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (96, 104)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "       ╔════════╗",
            "       ║        ║",
            "  ╔════╩╦══════╦╩════╗",
            "  ║▒░▒▒░║      ║▒░▒▒░║",
            "  ║·▒░░▒║╔════╗║░▒░░▒║",
            "  ║▒░▒▒░║║◉░░◉║║▒░▒▒░║",
            "  ║░▒⌬░▒║║░▼▼░║║░▒⌬░▒║",
            "  ║▒░▒▒░║╚╦╦╦╦╝║▒░▒▒░║",
            "  ║░▒░░▒║ ╵╵╵╵ ║░▒░░▒║",
            "  ║▒░▒▒░║▒░▒▒░░║▒░▒▒░║",
            "  ║░▒░░▒║░▒░░▒▒║░▒░·▒║",
            "  ║▒░▒▒░║▒░▒▒░░║▒░▒▒░║",
            "  ╚╦════╩══════╩════╦╝",
            "   ║                ║",
            "   ╵                ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Lock", |s| {
                s.block(10).apply_self(Status::Ward, 2);
            }),
            MoveDef::new("Rattle", |s| {
                s.damage(6, 3);
            }),
            MoveDef::new("Crush", |s| {
                s.damage(20, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        LOCK
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            LOCK => RATTLE,
            RATTLE => CRUSH,
            _ => LOCK,
        }
    }
}
