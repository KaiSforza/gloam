use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct LanternToad;

impl EnemySpec for LanternToad {
    fn kind(&self) -> EnemyKind {
        EnemyKind::LanternToad
    }
    fn name(&self) -> &'static str {
        "Lantern Toad"
    }
    fn blurb(&self) -> &'static str {
        "Croaks to give its allies Strength."
    }
    fn hp_range(&self) -> (i32, i32) {
        (22, 26)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "     ╭─╮",
            "  ╭──╯✦╰──╮",
            " ╱◉╲░░░░░╱◉╲",
            "│▒▒▒╰───╯▒▒▒│",
            "╰╮▐▌▒▒▒▒▒▐▌╭╯",
            " ╰┘╰─────╯└╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::ToadCroak, EnemyMove::ToadSlam]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::ToadCroak => "Croak",
            EnemyMove::ToadSlam => "Slam",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::ToadCroak => {
                s.block(6).apply_allies(Status::Strength, 1);
            }
            EnemyMove::ToadSlam => {
                s.damage(9, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(60) { ToadCroak } else { ToadSlam }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == ToadCroak || !rng.chance(50) {
            ToadSlam
        } else {
            ToadCroak
        }
    }
}
