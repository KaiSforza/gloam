use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct RotHound;

impl EnemySpec for RotHound {
    fn kind(&self) -> EnemyKind {
        EnemyKind::RotHound
    }
    fn name(&self) -> &'static str {
        "Rot Hound"
    }
    fn blurb(&self) -> &'static str {
        "Fast and mean; howls to grow stronger."
    }
    fn hp_range(&self) -> (i32, i32) {
        (28, 32)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ╱╲    ╱╲",
            "  ╱▒▒╲────╱▒▒╲",
            "│▒▒◉▒▒▒▒▒▒▒▒◉▒▒│",
            "│▒▒▒╰─▼──▼─╯▒▒▒│",
            "╰╮▓╭╮▒╭──╮▒╭╮▓╭╯",
            " ╰─╯╰──╯╰──╯╰─╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::HoundLunge, EnemyMove::HoundHowl]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::HoundLunge => "Lunge",
            EnemyMove::HoundHowl => "Howl",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::HoundLunge => {
                s.damage(3, 2);
            }
            EnemyMove::HoundHowl => {
                s.apply(Status::Vulnerable, 1)
                    .apply_self(Status::Strength, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(70) {
            HoundLunge
        } else {
            HoundHowl
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == HoundHowl || !rng.chance(40) {
            HoundLunge
        } else {
            HoundHowl
        }
    }
}
