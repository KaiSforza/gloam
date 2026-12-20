use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::PallbearerDirge => {
                s.block(8).apply_allies(Status::Strength, 1);
            }
            EnemyMove::PallbearerHeave => {
                s.damage(14, 1);
            }
            _ => {}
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
