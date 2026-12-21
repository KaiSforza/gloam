use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct MireMidge;

pub const STING: EnemyMove = EnemyMove::new(EnemyKind::MireMidge, 0);
pub const DRONE: EnemyMove = EnemyMove::new(EnemyKind::MireMidge, 1);

impl EnemySpec for MireMidge {
    fn kind(&self) -> EnemyKind {
        EnemyKind::MireMidge
    }
    fn name(&self) -> &'static str {
        "Mire Midge"
    }
    fn blurb(&self) -> &'static str {
        "Stings and drones. Always in a cloud."
    }
    fn hp_range(&self) -> (i32, i32) {
        (6, 9)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ◦     ╱░╲ ╱╲",
            "      ╱▒░╱░▒╲",
            "  ╭────╮",
            "◂╶┤◉◉▒▒│     ◦",
            "  │▼▲▼▲│",
            "  ╰┬┬──╯   ·",
            "   ╵╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Sting", |s| {
                s.damage(3, 1);
            }),
            MoveDef::new("Drone", |s| {
                s.apply(Status::Weak, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(65) { STING } else { DRONE }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == DRONE || rng.chance(70) {
            STING
        } else {
            DRONE
        }
    }
}
