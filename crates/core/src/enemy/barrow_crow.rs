use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct BarrowCrow;

impl EnemySpec for BarrowCrow {
    fn kind(&self) -> EnemyKind {
        EnemyKind::BarrowCrow
    }
    fn name(&self) -> &'static str {
        "Barrow Crow"
    }
    fn blurb(&self) -> &'static str {
        "Pecks twice, or caws to strengthen its flock and weaken you."
    }
    fn hp_range(&self) -> (i32, i32) {
        (24, 28)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "╲╲╲╭──╮",
            " ╲▒│▓◉╰━━╸",
            "  ╲╰╮▒╭╯",
            "   ╰┬┬╯",
            "  ╔═╧╧═╗",
            "  ╚════╝",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::CrowPeck, EnemyMove::CrowCaw]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::CrowPeck => "Peck",
            EnemyMove::CrowCaw => "Caw",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::CrowPeck => vec![Attack { damage: 4, hits: 2 }],
            EnemyMove::CrowCaw => vec![
                BuffAllies {
                    status: Status::Strength,
                    amount: 1,
                },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::CrowPeck
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            CrowCaw => CrowPeck,
            _ => {
                if rng.chance(35) {
                    CrowCaw
                } else {
                    CrowPeck
                }
            }
        }
    }
}
