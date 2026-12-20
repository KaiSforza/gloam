use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::card::CardId;
use crate::effect::Script;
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
        "Coughs you frail, smothers your hand with Haze, then lashes."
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::WretchCough => {
                s.apply(Status::Frail, 2);
            }
            EnemyMove::WretchLash => {
                s.damage(16, 1);
            }
            EnemyMove::WretchSmother => {
                s.block(10).add_to_discard(CardId::Haze, 2);
            }
            _ => {}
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
