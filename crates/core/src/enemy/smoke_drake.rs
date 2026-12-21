use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct SmokeDrake;

pub const SMOG: EnemyMove = EnemyMove::new(EnemyKind::SmokeDrake, 0);
pub const TAIL: EnemyMove = EnemyMove::new(EnemyKind::SmokeDrake, 1);
pub const BREATH: EnemyMove = EnemyMove::new(EnemyKind::SmokeDrake, 2);

impl EnemySpec for SmokeDrake {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SmokeDrake
    }
    fn name(&self) -> &'static str {
        "Smoke Drake"
    }
    fn blurb(&self) -> &'static str {
        "Chokes your hand with Haze, whips its tail, and breathes twice."
    }
    fn hp_range(&self) -> (i32, i32) {
        (58, 64)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ⠢    ⠔▓╲     ╱▓⠢",
            "  ⠒⠔⠢      ╲▓▒╲ ╱▒▓╱",
            "            ╲▓▒▓█╱",
            "       ┏━━━━━━━━━━━━━━━┓",
            " ┏━━━━━┫▒░▒▓░▒░▓▒░▒▓░▒░┃⠒⠔",
            " ┃◉░◉░░┃▒░▓▒░▒▓░▒░▓✦░▒▓┃ ⠢",
            " ┃▒▓▒░▒┃▒▓░▒░▓▒░╲▓░▒░▓▒┃  ⠒",
            " ┃▓▒░▒▓┃▓▒░▒╱░▒░▓▒░▒▓░▒┃",
            " ┗━━━━━┻━━━━┳━━━━━━┳━━━┛",
            "            ╹      ╹",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Smog", |s| {
                s.apply(Status::Weak, 1).add_to_discard(CardId::Haze, 2);
            }),
            MoveDef::new("Tail", |s| {
                s.damage(14, 1);
            }),
            MoveDef::new("Breath", |s| {
                s.damage(9, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        SMOG
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            SMOG => BREATH,
            BREATH => TAIL,
            _ => SMOG,
        }
    }
}
