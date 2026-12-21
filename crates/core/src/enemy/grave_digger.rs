use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::card::CardId;
use crate::seed::Rng;

pub struct GraveDigger;

pub const CHOP: EnemyMove = EnemyMove::new(EnemyKind::GraveDigger, 0);
pub const BURY: EnemyMove = EnemyMove::new(EnemyKind::GraveDigger, 1);
pub const HEAVE: EnemyMove = EnemyMove::new(EnemyKind::GraveDigger, 2);

impl EnemySpec for GraveDigger {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GraveDigger
    }
    fn name(&self) -> &'static str {
        "Grave Digger"
    }
    fn blurb(&self) -> &'static str {
        "Chops, buries your hand in Gnaw, then heaves a heavy blow."
    }
    fn hp_range(&self) -> (i32, i32) {
        (40, 46)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╔════╗          ╷",
            "  ║◉░░◉║          ║",
            "  ║░▼▼╲║          ║",
            "  ╚╦╦╦╦╝          ║",
            "   ║║║║           ║",
            " ╔═╩╩╩╩═══════╗   ║",
            " ║▓▒░▓▒▓░▓▓▒░▓╠═══╣",
            " ║▓░▓▓╱░▓▒▓░▓▓║ ╔═╩═╗",
            " ║░▓▒▓░▓▓╱░▓▒▓║ ║▒▒▒║",
            " ╚═╦═══════╦══╝ ║▒░▒║",
            "   ╵ ▒░▒░▒ ╵    ╚═══╝",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Chop", |s| {
                s.damage(9, 1);
            }),
            MoveDef::new("Bury", |s| {
                s.block(8).add_to_discard(CardId::Gnaw, 1);
            }),
            MoveDef::new("Heave", |s| {
                s.damage(14, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        CHOP
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            CHOP => BURY,
            BURY => HEAVE,
            _ => CHOP,
        }
    }
}
