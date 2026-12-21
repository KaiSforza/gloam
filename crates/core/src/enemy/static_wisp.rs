use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct StaticWisp;

pub const CHARGE: EnemyMove = EnemyMove::new(EnemyKind::StaticWisp, 0);
pub const ZAP: EnemyMove = EnemyMove::new(EnemyKind::StaticWisp, 1);

impl EnemySpec for StaticWisp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::StaticWisp
    }
    fn name(&self) -> &'static str {
        "Static Wisp"
    }
    fn blurb(&self) -> &'static str {
        "Charges to harden and empower its allies, then zaps twice."
    }
    fn hp_range(&self) -> (i32, i32) {
        (22, 26)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ✦        ✦",
            "    ╲┏━━━━┓╱",
            "     ┃◉░░◉┃",
            "   ╱ ┃▓▒░░┃ ╲",
            "  ╱  ┃░▓▒░┃  ╱",
            "   ╲ ┗━╸ ╺┛ ╲",
            "        ╱",
            "       ╱",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Charge", |s| {
                s.block(6).apply_allies(Status::Strength, 2);
            }),
            MoveDef::new("Zap", |s| {
                s.damage(5, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        CHARGE
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            CHARGE => ZAP,
            _ => {
                if rng.chance(35) {
                    CHARGE
                } else {
                    ZAP
                }
            }
        }
    }
}
