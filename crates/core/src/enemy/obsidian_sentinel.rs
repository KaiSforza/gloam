use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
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
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::SentinelGuard => vec![
                Block(18),
                Buff {
                    status: Status::Thorns,
                    amount: 4,
                },
            ],
            EnemyMove::SentinelSlash => vec![Attack {
                damage: 22,
                hits: 1,
            }],
            EnemyMove::SentinelShatter => vec![
                Attack {
                    damage: 10,
                    hits: 2,
                },
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
            ],
            _ => vec![],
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
