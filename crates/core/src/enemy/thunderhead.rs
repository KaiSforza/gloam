use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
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
            "    ╭────╮╭────╮    ",
            "  ╭─╯░░░░╰╯░░░░╰─╮  ",
            " ╭╯░░░░░░░░░░░░░░╰╮ ",
            " │░░░ ◉░░░░░░◉ ░░░│ ",
            " ╰╮░░░░╲╱╲╱╲╱░░░░╭╯ ",
            "     ▼  ▼  ▼  ▼     ",
            "     ╵  ╵  ╵  ╵     ",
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
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::ThunderGather => vec![
                Block(14),
                Buff {
                    status: Status::Strength,
                    amount: 2,
                },
            ],
            EnemyMove::ThunderDownpour => vec![
                Attack { damage: 5, hits: 4 },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::ThunderBolt => vec![Attack {
                damage: 28,
                hits: 1,
            }],
            _ => vec![],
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
