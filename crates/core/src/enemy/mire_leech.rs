use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct MireLeech;

impl EnemySpec for MireLeech {
    fn kind(&self) -> EnemyKind {
        EnemyKind::MireLeech
    }
    fn name(&self) -> &'static str {
        "Mire Leech"
    }
    fn blurb(&self) -> &'static str {
        "Bites, and latches on to weaken you."
    }
    fn hp_range(&self) -> (i32, i32) {
        (11, 15)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╭──╮╭────╮",
            " ╱◉▒◉╰╯▒╭─╮░╲╌·",
            "│▒╭───╮▒│░╰╮░│",
            "╰─╯   ╰─╯  ╰─╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::LeechBite, EnemyMove::LeechLatch]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::LeechBite => "Bite",
            EnemyMove::LeechLatch => "Latch",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::LeechBite => {
                s.damage(5, 1);
            }
            EnemyMove::LeechLatch => {
                s.damage(2, 1).apply(Status::Weak, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(65) {
            LeechBite
        } else {
            LeechLatch
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == LeechLatch || rng.chance(65) {
            LeechBite
        } else {
            LeechLatch
        }
    }
}
