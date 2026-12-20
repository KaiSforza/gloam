use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::CrowPeck => {
                s.damage(4, 2);
            }
            EnemyMove::CrowCaw => {
                s.apply_allies(Status::Strength, 1).apply(Status::Weak, 1);
            }
            _ => {}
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
