use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct HollowPenitent;

impl EnemySpec for HollowPenitent {
    fn kind(&self) -> EnemyKind {
        EnemyKind::HollowPenitent
    }
    fn name(&self) -> &'static str {
        "Hollow Penitent"
    }
    fn blurb(&self) -> &'static str {
        "Takes a vow that grows its Strength every turn, then strikes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (34, 40)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ╭───╮",
            "   ╱▓▓▓▓▓╲",
            "   │▓▓▓▓▓│",
            "  ╭╯▒▓◉▓▓╰╮",
            " ╱▒▒╲──╱▒▒▒╲",
            "╰─╵─╵──╵─╵─╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::PenitentVow, EnemyMove::PenitentStrike]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::PenitentVow => "Vow",
            EnemyMove::PenitentStrike => "Strike",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::PenitentVow => {
                s.apply_self(Status::Ritual, 1);
            }
            EnemyMove::PenitentStrike => {
                s.damage(8, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::PenitentVow
    }
    fn next_move(&self, _prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        PenitentStrike
    }
}
