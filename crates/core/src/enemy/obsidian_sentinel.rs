use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct ObsidianSentinel;

pub const GUARD: EnemyMove = EnemyMove::new(EnemyKind::ObsidianSentinel, 0);
pub const SLASH: EnemyMove = EnemyMove::new(EnemyKind::ObsidianSentinel, 1);
pub const SHATTER: EnemyMove = EnemyMove::new(EnemyKind::ObsidianSentinel, 2);

impl EnemySpec for ObsidianSentinel {
    fn kind(&self) -> EnemyKind {
        EnemyKind::ObsidianSentinel
    }
    fn name(&self) -> &'static str {
        "Obsidian Sentinel"
    }
    fn blurb(&self) -> &'static str {
        "Elite: guards behind Thorns, slashes, and shatters you Vulnerable."
    }
    fn hp_range(&self) -> (i32, i32) {
        (140, 150)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "      ╻  ╻",
            "    ┏━┻━━┻━┓",
            "    ┃▓▒▓█▒▓┃     ╱╲  ╱╲",
            "    ┃▓◉░◉▒▓┃   ┏━━━━━━━━┓",
            "    ┃▓█▒▓▓█┃   ┃▓█▒▓▓█▓▒┃",
            "  ┏━┻━━━━━━┻━┓ ┃█▓▒▓╱▒▓▓┃",
            "  ┃▒▓▓█▓▒▓█▒▓┃ ┃▒▓▓╱▓▒▓█┃",
            "  ┃▒▓╱▒▓▓█▓▒▓┣━┫▒▓╱▒▓▓█▓┃",
            "  ┃▓█▓▒◌█▒▓▓█┃ ┃▓█▓▒▓⌬▒▓┃",
            "  ┃█▒▓▓█▓▒╲█▒┃ ┃█▒▓▓█▓▒▓┃",
            "  ┃▓▒▓█▒▓▓█▓▒┃ ┃▓▒▓█▒▓▓█┃",
            "  ┗━━┳━━━━━┳━┛ ┗━━━━━━━━┛",
            "     ┃     ┃",
            "     ┃     ┃",
            "   ░▓╹▓░ ░▓╹▓░",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Guard", |s| {
                s.block(18).apply_self(Status::Thorns, 4);
            }),
            MoveDef::new("Slash", |s| {
                s.damage(22, 1);
            }),
            MoveDef::new("Shatter", |s| {
                s.damage(10, 2).apply(Status::Vulnerable, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        GUARD
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            GUARD => SLASH,
            SLASH => SHATTER,
            _ => GUARD,
        }
    }
}
