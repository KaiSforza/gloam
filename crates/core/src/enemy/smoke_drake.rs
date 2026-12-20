use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::card::CardId;
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct SmokeDrake;

impl EnemySpec for SmokeDrake {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SmokeDrake
    }
    fn name(&self) -> &'static str {
        "Smoke Drake"
    }
    fn blurb(&self) -> &'static str {
        "Chokes your hand with Haze, whips its tail, and breathes twice."
    }
    fn hp_range(&self) -> (i32, i32) {
        (58, 64)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            " ╱╲        ╱╲",
            "╱▓▓╲╭────╮╱▓▓╲",
            "│▒▓▓│◉▓▓◉│▓▓▒│",
            "╰╮▒▒╰┬┬┬┬╯▒▒╭╯",
            " ╰┬┬╯╵╵╵╵╰┬┬╯",
            "  ╵╵      ╵╵╰╌·",
            "               ·",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::DrakeSmog,
            EnemyMove::DrakeTail,
            EnemyMove::DrakeBreath,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::DrakeSmog => "Smog",
            EnemyMove::DrakeTail => "Tail",
            EnemyMove::DrakeBreath => "Breath",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::DrakeSmog => {
                s.apply(Status::Weak, 1).add_to_discard(CardId::Haze, 2);
            }
            EnemyMove::DrakeTail => {
                s.damage(14, 1);
            }
            EnemyMove::DrakeBreath => {
                s.damage(9, 2);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::DrakeSmog
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            DrakeSmog => DrakeBreath,
            DrakeBreath => DrakeTail,
            _ => DrakeSmog,
        }
    }
}
