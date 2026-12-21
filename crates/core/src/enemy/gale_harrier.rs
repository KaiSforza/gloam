use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct GaleHarrier;

pub const SCREECH: EnemyMove = EnemyMove::new(EnemyKind::GaleHarrier, 0);
pub const DIVE: EnemyMove = EnemyMove::new(EnemyKind::GaleHarrier, 1);

impl EnemySpec for GaleHarrier {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GaleHarrier
    }
    fn name(&self) -> &'static str {
        "Gale Harrier"
    }
    fn blurb(&self) -> &'static str {
        "Screeches you Frail and Vulnerable, then dives three times."
    }
    fn hp_range(&self) -> (i32, i32) {
        (38, 44)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "          ╱▒▒▒▒╲",
            " ⠒⠔      ╱▒▒▒▒▒▒╲",
            "        ╱▒▒▒▒▒▒▒▒╲",
            "   ·   ┏━━━━━━━━━━┓",
            "  ┏━━━━┫▒▓▒░░▒▓░▒▓┃╲",
            "◂▓┃◉░░░┃▒▓░▒▓▒░░▒▓┃ ╲▒",
            "  ┃▒░░▒┃▒░░▒▓░▒▓▒░┃  ╲▒",
            "  ┗━━━━┻━━━┳━━┳━━━┛   ╲▒",
            "     ⠒⠢    ╹  ╹",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Screech", |s| {
                s.apply(Status::Frail, 2).apply(Status::Vulnerable, 1);
            }),
            MoveDef::new("Dive", |s| {
                s.damage(6, 3);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        SCREECH
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            SCREECH => DIVE,
            _ => {
                if rng.chance(30) {
                    SCREECH
                } else {
                    DIVE
                }
            }
        }
    }
}
