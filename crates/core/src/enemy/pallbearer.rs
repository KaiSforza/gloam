use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct Pallbearer;

impl EnemySpec for Pallbearer {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Pallbearer
    }
    fn name(&self) -> &'static str {
        "Pallbearer"
    }
    fn blurb(&self) -> &'static str {
        "Elite (two of them): sings a dirge to harden and empower its partner, then heaves."
    }
    fn hp_range(&self) -> (i32, i32) {
        (52, 58)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "      ╭─────╮",
            "     ╱▓▓▓▓▓▓▓╲",
            "    │▓▓▓ ◉ ▓▓▓│",
            "════╪═════════╪════",
            "    │▒│▒▒▒▒▒│▒│",
            "    │▒│▒▒▒▒▒│▒│",
            "    ╰─╵─────╵─╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::PallbearerDirge, EnemyMove::PallbearerHeave]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::PallbearerDirge => "Dirge",
            EnemyMove::PallbearerHeave => "Heave",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::PallbearerDirge => vec![
                Block(8),
                BuffAllies {
                    status: Status::Strength,
                    amount: 1,
                },
            ],
            EnemyMove::PallbearerHeave => vec![Attack {
                damage: 14,
                hits: 1,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::PallbearerDirge
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            PallbearerDirge => PallbearerHeave,
            _ => {
                if rng.chance(40) {
                    PallbearerDirge
                } else {
                    PallbearerHeave
                }
            }
        }
    }
}
