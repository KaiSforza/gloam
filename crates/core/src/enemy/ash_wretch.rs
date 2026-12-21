use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct AshWretch;

pub const COUGH: EnemyMove = EnemyMove::new(EnemyKind::AshWretch, 0);
pub const LASH: EnemyMove = EnemyMove::new(EnemyKind::AshWretch, 1);
pub const SMOTHER: EnemyMove = EnemyMove::new(EnemyKind::AshWretch, 2);

impl EnemySpec for AshWretch {
    fn kind(&self) -> EnemyKind {
        EnemyKind::AshWretch
    }
    fn name(&self) -> &'static str {
        "Ash Wretch"
    }
    fn blurb(&self) -> &'static str {
        "Coughs you frail, smothers your hand with Haze, then lashes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (52, 58)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "     ┏━━━━┓",
            "     ┃◉░░◉┃  ┏━━━━┓",
            "     ┃░▒░░┃  ┃░▒✦▓┃",
            "    ┏┻━━━━┻━━┻━━━━┫",
            "    ┃▒░▒▓░▒░▓▒░▒▓░┃  ░",
            "    ┃▒░▓▒░▒▓░▒░▓▒░┃▒░",
            " ┏━━┫▒▓░▒░▓▒░▒▓░▒░┃ ░▒",
            " ┃  ┃▓▒░▒▓░▒░▓▒░▒▓┃ ·",
            "╺┛  ┗━╸ ╺━━╸ ╺━━━━┛",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Cough", |s| {
                s.apply(Status::Frail, 2);
            }),
            MoveDef::new("Lash", |s| {
                s.damage(16, 1);
            }),
            MoveDef::new("Smother", |s| {
                s.block(10).add_to_discard(CardId::Haze, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        COUGH
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            COUGH => LASH,
            LASH => SMOTHER,
            _ => COUGH,
        }
    }
}
