use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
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
            "  ╲  ╱          ╲  ╱",
            "   ╲╲╲╭────────╮╱╱╱",
            "    ╲╲╲╱ ◉  ◉ ╲╱╱╱",
            "       │  ╲╱  │",
            "      ╭╯▓▓▓▓▓▓╰╮",
            "      │▓▓▓▓▓▓▓▓│",
            "      ╰╲╱╲╱╲╱╲╱╯",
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
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::StagBellow => vec![
                Buff {
                    status: Status::Strength,
                    amount: 2,
                },
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
            ],
            EnemyMove::StagGore => vec![Attack {
                damage: 15,
                hits: 1,
            }],
            EnemyMove::StagCharge => vec![Attack { damage: 8, hits: 2 }, Block(8)],
            _ => vec![],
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
