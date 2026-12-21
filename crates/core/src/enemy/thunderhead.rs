use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct Thunderhead;

pub const GATHER: EnemyMove = EnemyMove::new(EnemyKind::Thunderhead, 0);
pub const DOWNPOUR: EnemyMove = EnemyMove::new(EnemyKind::Thunderhead, 1);
pub const BOLT: EnemyMove = EnemyMove::new(EnemyKind::Thunderhead, 2);

impl EnemySpec for Thunderhead {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Thunderhead
    }
    fn name(&self) -> &'static str {
        "Thunderhead"
    }
    fn blurb(&self) -> &'static str {
        "Elite: gathers the storm, drenches you weak, then strikes with lightning."
    }
    fn hp_range(&self) -> (i32, i32) {
        (130, 140)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ┏━━━━━━━━━━━━━━━━━━━━┓",
            "  ┃▓░▒▓▒░▓▒▓░▒▓▒░▓▒▓░▒▓┃",
            "  ┃░▓▒▓░▒▓▒░▓▒▓░▒▓▒░▓▒▓┃",
            "  ┗━━━━━┓▓▒▓░▓▒▓░▓┏━━━━┛",
            "   ╱    ┃▒▓░▒▓▒╲▓▒┃",
            "     ╱  ┃▒◉░◉▓░▒╲▒┃  ╱",
            "  ╱     ┃░▒▒▒░▓╱▓░┃     ╱",
            "    ╱   ┃▓▒▓░▒╱▒░▓┃    ╱",
            "        ┃▓▒░▓▒▓╲✦▓┃",
            "        ╱▓░▒▓▒░▓▒▓╲",
            "       ╱░▓▒▓░▒▓▒░▓▒╲",
            "      ╱▒▓▒░▓▒▓░▒▓▒░▓╲",
            "   ░▒░░▒░░▒░░▒░░▒░░▒░░",
            "      ▒░▒░▒░▒░▒░▒░▒░",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Gather Storm", |s| {
                s.block(14).apply_self(Status::Strength, 2);
            }),
            MoveDef::new("Downpour", |s| {
                s.damage(5, 4).apply(Status::Weak, 1);
            }),
            MoveDef::new("Lightning", |s| {
                s.damage(28, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        GATHER
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            GATHER => DOWNPOUR,
            DOWNPOUR => BOLT,
            _ => GATHER,
        }
    }
}
