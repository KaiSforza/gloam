use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct ObsidianSentinel;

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
            "   ╭────────╮",
            "  ╱▓╲──────╱▓╲",
            "  │▓▓◉▓▓▓▓◉▓▓│",
            " ◂┴───╲──╱───┴▸",
            "◂┤▓▓▓▓╲▒▒╱▓▓▓▓├▸",
            " │▓▓▓▓▓╱╲▓▓▓▓▓│",
            " ╰┬┬┬╯    ╰┬┬┬╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::SentinelGuard,
            EnemyMove::SentinelSlash,
            EnemyMove::SentinelShatter,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::SentinelGuard => "Guard",
            EnemyMove::SentinelSlash => "Slash",
            EnemyMove::SentinelShatter => "Shatter",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::SentinelGuard => {
                s.block(18).apply_self(Status::Thorns, 4);
            }
            EnemyMove::SentinelSlash => {
                s.damage(22, 1);
            }
            EnemyMove::SentinelShatter => {
                s.damage(10, 2).apply(Status::Vulnerable, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::SentinelGuard
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            SentinelGuard => SentinelSlash,
            SentinelSlash => SentinelShatter,
            _ => SentinelGuard,
        }
    }
}
