use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct GlassGolem;

pub const SPLINTER: EnemyMove = EnemyMove::new(EnemyKind::GlassGolem, 0);
pub const SHATTER: EnemyMove = EnemyMove::new(EnemyKind::GlassGolem, 1);
pub const MEND: EnemyMove = EnemyMove::new(EnemyKind::GlassGolem, 2);

impl EnemySpec for GlassGolem {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GlassGolem
    }
    fn name(&self) -> &'static str {
        "Glass Golem"
    }
    fn blurb(&self) -> &'static str {
        "Starts with Ward 2: the first two hits that land do 1 damage each. Splinters, shatters, then mends a Ward."
    }
    fn hp_range(&self) -> (i32, i32) {
        (44, 50)
    }
    fn start_statuses(&self) -> &'static [(Status, i32)] {
        &[(Status::Ward, 2)]
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ┏━━━━━┓   ⠒",
            "  ┃◉░◉░░┃      ⠔",
            "  ┃▒░▒░▒┃         ✦",
            " ┏┻━━━━━┻━━━━━━━━┓",
            " ┃█▓▒█▓█▒▓█▓▒█▓█▒┃",
            " ┃█▒▓█╲▒█▓█▒▓✦▓▒█┃",
            " ┃▒█▓█▒╲█▓▒╱▓█▒▓█┃ ·",
            " ┃▓█◇▒█▓█▒▓█╱▒█▓█┃",
            " ┃▓█▒▓█▓▒█▓█▒▓█▓▒┃",
            " ┗━━┳━━━━━━━━━┳━━┛",
            "    ╹         ╹",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Splinter", |s| {
                s.damage(5, 3);
            }),
            MoveDef::new("Shatter", |s| {
                s.damage(14, 1);
            }),
            MoveDef::new("Mend", |s| {
                s.block(8).apply_self(Status::Ward, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        SPLINTER
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            SPLINTER => SHATTER,
            SHATTER => MEND,
            _ => SPLINTER,
        }
    }
}
