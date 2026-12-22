use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct ReedShade;

pub const LASH: EnemyMove = EnemyMove::new(EnemyKind::ReedShade, 0);
pub const SNARE: EnemyMove = EnemyMove::new(EnemyKind::ReedShade, 1);

impl EnemySpec for ReedShade {
    fn kind(&self) -> EnemyKind {
        EnemyKind::ReedShade
    }
    fn name(&self) -> &'static str {
        "Reed Shade"
    }
    fn blurb(&self) -> &'static str {
        "Starts with Ward 1: the first hit that lands does 1 damage. Lashes, and snares you Weak."
    }
    fn hp_range(&self) -> (i32, i32) {
        (13, 17)
    }
    fn start_statuses(&self) -> &'static [(Status, i32)] {
        &[(Status::Ward, 1)]
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╲ ╷ ╷ ╷ ╱",
            "◦ ╭─┴─┴─┴─╮",
            "  │░◉░◉░░░│",
            "  │▒▒░░▒▒▒│ ◌",
            "  │▒▒░▒░▒░│",
            "  ╰╮▒░░▒▒╭╯ ·",
            "   ╰╮░▒░╭╯",
            "    ╰╮ ╭╯",
            "  ·  ╰─╯",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Lash", |s| {
                s.damage(6, 1);
            }),
            MoveDef::new("Snare", |s| {
                s.damage(3, 1).apply(Status::Weak, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(50) { LASH } else { SNARE }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        if prev == LASH { SNARE } else { LASH }
    }
}
