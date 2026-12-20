use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct ShroudWidow;

impl EnemySpec for ShroudWidow {
    fn kind(&self) -> EnemyKind {
        EnemyKind::ShroudWidow
    }
    fn name(&self) -> &'static str {
        "Shroud Widow"
    }
    fn blurb(&self) -> &'static str {
        "Spins a web that weakens and frails you, then bites twice."
    }
    fn hp_range(&self) -> (i32, i32) {
        (32, 36)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "──┬─┬──┬──",
            "  │ ╭──╮",
            " ╱│╱◉▓◉╲╲",
            "╱╱╰╮╰──╯╭╯╲",
            " ╵╵╰╮╭╯╰╮╭╯",
            "    ╵╵  ╵╵",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::WidowWeb, EnemyMove::WidowBite]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::WidowWeb => "Spin Web",
            EnemyMove::WidowBite => "Bite",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::WidowWeb => {
                s.apply(Status::Weak, 2).apply(Status::Frail, 1);
            }
            EnemyMove::WidowBite => {
                s.damage(6, 2);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::WidowWeb
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            WidowWeb => WidowBite,
            _ => {
                if rng.chance(50) {
                    WidowWeb
                } else {
                    WidowBite
                }
            }
        }
    }
}
