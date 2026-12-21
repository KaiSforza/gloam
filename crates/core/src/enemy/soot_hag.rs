use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct SootHag;

pub const HEX: EnemyMove = EnemyMove::new(EnemyKind::SootHag, 0);
pub const CLAW: EnemyMove = EnemyMove::new(EnemyKind::SootHag, 1);

impl EnemySpec for SootHag {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SootHag
    }
    fn name(&self) -> &'static str {
        "Soot Hag"
    }
    fn blurb(&self) -> &'static str {
        "Hexes you frail and weak, then claws."
    }
    fn hp_range(&self) -> (i32, i32) {
        (44, 50)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "        ┏━━━━━━━━━┓",
            "┏┓      ┃░▓▒◌░▒▓▒░┃",
            "┃╹┏━━━━━┫▒▓▒░▓▒▓░▒┃·",
            "┃ ┃░◉░◉░┃▒▓░╲▓▒░▓▒┃",
            "┃ ┃▒░▓▒▓┃▒░▓▒╲░▒▓▒┃",
            "┣━┫░▒▓▒░┃░▒▓▒░▓▒▓░┃",
            "╹ ┗━┳━━━┻━━━┳━━━┳━┛",
            "    ╹       ╹   ╹",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Hex", |s| {
                s.apply(Status::Frail, 1).apply(Status::Weak, 1);
            }),
            MoveDef::new("Claw", |s| {
                s.damage(12, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        HEX
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            HEX => CLAW,
            _ => {
                if rng.chance(35) {
                    HEX
                } else {
                    CLAW
                }
            }
        }
    }
}
