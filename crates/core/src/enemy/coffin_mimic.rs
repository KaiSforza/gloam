use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct CoffinMimic;

impl EnemySpec for CoffinMimic {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CoffinMimic
    }
    fn name(&self) -> &'static str {
        "Coffin Mimic"
    }
    fn blurb(&self) -> &'static str {
        "Snaps shut on you, then locks its lid and grows Thorns."
    }
    fn hp_range(&self) -> (i32, i32) {
        (48, 54)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            " ╷ ╷  ╷ ╷",
            "╭┴─┴──┴─┴╮",
            "│ ◉    ◉ │",
            "│▼▼▼▼▼▼▼▼│",
            "│▲▲▲▲▲▲▲▲│",
            "╰╵──────╵╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::MimicSnap, EnemyMove::MimicLid]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::MimicSnap => "Snap",
            EnemyMove::MimicLid => "Lid Shut",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::MimicSnap => {
                s.damage(14, 1);
            }
            EnemyMove::MimicLid => {
                s.block(12).apply_self(Status::Thorns, 2);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::MimicLid
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            MimicLid => MimicSnap,
            _ => {
                if rng.chance(40) {
                    MimicLid
                } else {
                    MimicSnap
                }
            }
        }
    }
}
