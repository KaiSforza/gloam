use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct SlagBeetle;

impl EnemySpec for SlagBeetle {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SlagBeetle
    }
    fn name(&self) -> &'static str {
        "Slag Beetle"
    }
    fn blurb(&self) -> &'static str {
        "Armours up with Thorns, then rams."
    }
    fn hp_range(&self) -> (i32, i32) {
        (54, 60)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╱╲    ╱╲",
            "   ╭┴────┴╮",
            " ◂╱▓▓╱██╲▓▓╲▸",
            "◂┤ ◉▓▓││▓▓◉ ├▸",
            " │▓▓▓▓││▓▓▓▓│",
            " ╰╯╰╯╰╯╰╯╰╯╰╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::BeetleArmor, EnemyMove::BeetleRam]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::BeetleArmor => "Armor",
            EnemyMove::BeetleRam => "Ram",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::BeetleArmor => vec![
                Block(14),
                Buff {
                    status: Status::Thorns,
                    amount: 2,
                },
            ],
            EnemyMove::BeetleRam => vec![Attack {
                damage: 16,
                hits: 1,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::BeetleArmor
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            BeetleArmor => BeetleRam,
            _ => {
                if rng.chance(35) {
                    BeetleArmor
                } else {
                    BeetleRam
                }
            }
        }
    }
}
