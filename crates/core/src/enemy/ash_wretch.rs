use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct AshWretch;

impl EnemySpec for AshWretch {
    fn kind(&self) -> EnemyKind {
        EnemyKind::AshWretch
    }
    fn name(&self) -> &'static str {
        "Ash Wretch"
    }
    fn blurb(&self) -> &'static str {
        "Coughs Poison over you, smothers your hand with Haze, then lashes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (52, 58)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "      · ˙",
            "   ╭────╮ ·",
            "  ╱▓◉▓▓◉▓╲░",
            " │▓▓╲▒▒╱▓▓│ ·",
            "╭┴▓▒╱▓▓╲▒▓┴╮",
            "│▒░▒░▒░▒░░▒│",
            "╰╌╴ ·  ╶╌╌╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::WretchCough,
            EnemyMove::WretchLash,
            EnemyMove::WretchSmother,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::WretchCough => "Cough",
            EnemyMove::WretchLash => "Lash",
            EnemyMove::WretchSmother => "Smother",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::WretchCough => vec![Debuff {
                status: Status::Poison,
                amount: 3,
            }],
            EnemyMove::WretchLash => vec![Attack {
                damage: 16,
                hits: 1,
            }],
            EnemyMove::WretchSmother => vec![
                Block(10),
                AddCard {
                    card: CardId::Haze,
                    count: 2,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::WretchCough
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            WretchCough => WretchLash,
            WretchLash => WretchSmother,
            _ => WretchCough,
        }
    }
}
