use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct HexedStag;

impl EnemySpec for HexedStag {
    fn kind(&self) -> EnemyKind {
        EnemyKind::HexedStag
    }
    fn name(&self) -> &'static str {
        "Hexed Stag"
    }
    fn blurb(&self) -> &'static str {
        "Bellows to grow stronger and leave you exposed, then gores and charges."
    }
    fn hp_range(&self) -> (i32, i32) {
        (78, 86)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "╲╷  ╷╱    ╲╷  ╷╱",
            " ╲╲╱╱╭────╮╲╲╱╱",
            "   ╲╱╱╲──╱╲╲╱",
            "     │◉  ◉│",
            "     ╰╮◇ ╭╯",
            "    ░╱▒╲╱▒╲░",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::StagBellow,
            EnemyMove::StagGore,
            EnemyMove::StagCharge,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::StagBellow => "Bellow",
            EnemyMove::StagGore => "Gore",
            EnemyMove::StagCharge => "Charge",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::StagBellow => {
                s.apply_self(Status::Strength, 2)
                    .apply(Status::Vulnerable, 1);
            }
            EnemyMove::StagGore => {
                s.damage(15, 1);
            }
            EnemyMove::StagCharge => {
                s.damage(8, 2).block(8);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        StagBellow
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            StagBellow => StagGore,
            StagGore => StagCharge,
            _ => StagBellow,
        }
    }
}
