use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct SlagBeetle;

pub const ARMOR: EnemyMove = EnemyMove::new(EnemyKind::SlagBeetle, 0);
pub const RAM: EnemyMove = EnemyMove::new(EnemyKind::SlagBeetle, 1);

impl EnemySpec for SlagBeetle {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SlagBeetle
    }
    fn name(&self) -> &'static str {
        "Slag Beetle"
    }
    fn blurb(&self) -> &'static str {
        "Armours up with Thorns, then rams."
    }
    fn hp_range(&self) -> (i32, i32) {
        (54, 60)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ◦    ◦",
            "   ╲  ╱ ┏━━━━━┳━━━┳━━━┓",
            "  ┏━━━━━┫▓▒▓▒█┃▓█▓┃╲▒█┃",
            "  ┃░◉░◉░┃▓╲█▓▒┃▒✦▓┃█▓▒┃",
            "  ┃▓▒█▓▓┃▓▒╲▓▓┃▓▒▓┃█▓▓┃",
            "  ┗┳━┳━┳┻━━┳━━┻━┳━┻━━┳┛",
            "   ┃ ┃ ┃   ┃    ┃    ┃",
            "   ╹ ╹ ╹   ╹    ╹    ╹",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Armor", |s| {
                s.block(14).apply_self(Status::Thorns, 2);
            }),
            MoveDef::new("Ram", |s| {
                s.damage(16, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        ARMOR
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            ARMOR => RAM,
            _ => {
                if rng.chance(35) {
                    ARMOR
                } else {
                    RAM
                }
            }
        }
    }
}
