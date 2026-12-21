use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct RotHound;

pub const LUNGE: EnemyMove = EnemyMove::new(EnemyKind::RotHound, 0);
pub const HOWL: EnemyMove = EnemyMove::new(EnemyKind::RotHound, 1);

impl EnemySpec for RotHound {
    fn kind(&self) -> EnemyKind {
        EnemyKind::RotHound
    }
    fn name(&self) -> &'static str {
        "Rot Hound"
    }
    fn blurb(&self) -> &'static str {
        "Fast and mean; howls to grow stronger."
    }
    fn hp_range(&self) -> (i32, i32) {
        (28, 32)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╷   ╷   ╱╲  ╱╲  ╱╲  ◦",
            "◦ ╭┴───┴─────────────╮",
            "  │╲░▒▒╱░▒░▒▒░▒░░▒▒░▒│ ◌",
            "  │░◉░◉▒░▒░░▒▒░▒░·▒░░│",
            "  │▼▲▼▲▼▲▼▒╌╌╌╌╌╌╌╌▒░│",
            "  │▲▼▲▼▲▼▲░╌╌╌╌╌╌╌╌╌▒│",
            "  │▒░░▒░▒▒░╌╌╌╌·╌╌╌▒▒│",
            "  │▒▒░▒░◦▒▒░▒░▒▒░░▒░▒│",
            "  ╰─┬─┬────────┬─┬───╯",
            "    │ │        │ │",
            "    ╵ ╵        ╵ ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Lunge", |s| {
                s.damage(3, 2);
            }),
            MoveDef::new("Howl", |s| {
                s.apply(Status::Vulnerable, 1)
                    .apply_self(Status::Strength, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(70) { LUNGE } else { HOWL }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == HOWL || !rng.chance(40) {
            LUNGE
        } else {
            HOWL
        }
    }
}
