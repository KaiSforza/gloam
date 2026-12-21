use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct LanternToad;

pub const CROAK: EnemyMove = EnemyMove::new(EnemyKind::LanternToad, 0);
pub const SLAM: EnemyMove = EnemyMove::new(EnemyKind::LanternToad, 1);

impl EnemySpec for LanternToad {
    fn kind(&self) -> EnemyKind {
        EnemyKind::LanternToad
    }
    fn name(&self) -> &'static str {
        "Lantern Toad"
    }
    fn blurb(&self) -> &'static str {
        "Croaks to give its allies Strength."
    }
    fn hp_range(&self) -> (i32, i32) {
        (22, 26)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "              ╭─╮   ◦",
            "              │◌│",
            "   ╭─╮ ╭─╮    ╰┬╯  ◌",
            "   │◉│ │◉│     │",
            "  ╭┴─┴─┴─┴─────┴───╮",
            "  │▒░▒░▒▒░░▒░▒▒░▒·░│",
            "  │▼▲▼▲▼▲▼▲▼▲░·▒░▒░│",
            "  │╌╌╌╌╌╌╌╌╌╌░▒▒░◦▒│",
            "  │░▒▒░▒░▒▒░░▒░▒▒░▒│",
            "  ╰─┬─┬──────┬─┬───╯",
            "    ╵ ╵      ╵ ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Croak", |s| {
                s.block(6).apply_allies(Status::Strength, 1);
            }),
            MoveDef::new("Slam", |s| {
                s.damage(9, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(60) { CROAK } else { SLAM }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == CROAK || !rng.chance(50) {
            SLAM
        } else {
            CROAK
        }
    }
}
