use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::BeetleArmor => {
                s.block(14).apply_self(Status::Thorns, 2);
            }
            EnemyMove::BeetleRam => {
                s.damage(16, 1);
            }
            _ => {}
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
