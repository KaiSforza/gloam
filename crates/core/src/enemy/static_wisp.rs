use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct StaticWisp;

impl EnemySpec for StaticWisp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::StaticWisp
    }
    fn name(&self) -> &'static str {
        "Static Wisp"
    }
    fn blurb(&self) -> &'static str {
        "Charges to harden and empower its allies, then zaps twice."
    }
    fn hp_range(&self) -> (i32, i32) {
        (22, 26)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ϟ     ϟ",
            "  ╭─────╮",
            "╭─╯◉   ◉╰─╮",
            "╰╮░▒▒▒▒▒░╭╯",
            " ╰╌╴   ╶╌╯",
            "   ·   ·",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::StaticCharge, EnemyMove::StaticZap]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::StaticCharge => "Charge",
            EnemyMove::StaticZap => "Zap",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::StaticCharge => {
                s.block(6).apply_allies(Status::Strength, 2);
            }
            EnemyMove::StaticZap => {
                s.damage(5, 2);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::StaticCharge
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            StaticCharge => StaticZap,
            _ => {
                if rng.chance(35) {
                    StaticCharge
                } else {
                    StaticZap
                }
            }
        }
    }
}
