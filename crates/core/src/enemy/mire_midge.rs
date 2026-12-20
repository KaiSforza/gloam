use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct MireMidge;

impl EnemySpec for MireMidge {
    fn kind(&self) -> EnemyKind {
        EnemyKind::MireMidge
    }
    fn name(&self) -> &'static str {
        "Mire Midge"
    }
    fn blurb(&self) -> &'static str {
        "Stings and drones. Always in a cloud."
    }
    fn hp_range(&self) -> (i32, i32) {
        (6, 9)
    }
    fn art(&self) -> &'static [&'static str] {
        &["╲╌╲ ▄▄ ╱╌╱", " ╲╲▐◉◉▌╱╱", "   ╰▒▒╯", "    ╰╴", "  ·    ·"]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::MidgeSting, EnemyMove::MidgeDrone]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::MidgeSting => "Sting",
            EnemyMove::MidgeDrone => "Drone",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::MidgeSting => {
                s.damage(3, 1);
            }
            EnemyMove::MidgeDrone => {
                s.apply(Status::Weak, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(65) {
            MidgeSting
        } else {
            MidgeDrone
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == MidgeDrone || rng.chance(70) {
            MidgeSting
        } else {
            MidgeDrone
        }
    }
}
