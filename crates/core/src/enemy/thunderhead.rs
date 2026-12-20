use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct Thunderhead;

impl EnemySpec for Thunderhead {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Thunderhead
    }
    fn name(&self) -> &'static str {
        "Thunderhead"
    }
    fn blurb(&self) -> &'static str {
        "Elite: gathers the storm, drenches you weak, then strikes with lightning."
    }
    fn hp_range(&self) -> (i32, i32) {
        (130, 140)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╭────╮╭────╮",
            " ╭─╯▒▒▒▒╰╯▒▒▒▒╰─╮",
            "╭╯▒▒╲─╮▒▒▒▒╭─╱▒▒╰╮",
            "│░░░◉░╰────╯░◉░░░│",
            "╰─╮▒▒▒▒▒▒▒▒▒▒▒▒╭─╯",
            "  ╵    ╲╲     ╵",
            "        ╱╱  ╵",
            "        ╵",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::ThunderGather,
            EnemyMove::ThunderDownpour,
            EnemyMove::ThunderBolt,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::ThunderGather => "Gather Storm",
            EnemyMove::ThunderDownpour => "Downpour",
            EnemyMove::ThunderBolt => "Lightning",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::ThunderGather => {
                s.block(14).apply_self(Status::Strength, 2);
            }
            EnemyMove::ThunderDownpour => {
                s.damage(5, 4).apply(Status::Weak, 1);
            }
            EnemyMove::ThunderBolt => {
                s.damage(28, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::ThunderGather
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            ThunderGather => ThunderDownpour,
            ThunderDownpour => ThunderBolt,
            _ => ThunderGather,
        }
    }
}
