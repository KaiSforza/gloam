use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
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
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::PenitentVow => vec![Buff {
                status: Status::Ritual,
                amount: 1,
            }],
            EnemyMove::PenitentStrike => vec![Attack { damage: 8, hits: 1 }],
            _ => vec![],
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
