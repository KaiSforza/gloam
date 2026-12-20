use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct TombWight;

impl EnemySpec for TombWight {
    fn kind(&self) -> EnemyKind {
        EnemyKind::TombWight
    }
    fn name(&self) -> &'static str {
        "Tomb Wight"
    }
    fn blurb(&self) -> &'static str {
        "Drains your Strength with every blow, or chills you Vulnerable."
    }
    fn hp_range(&self) -> (i32, i32) {
        (36, 42)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╭───╮",
            "  ╱▓▓▓▓▓╲",
            " │▓▓◉▓▓▓▓│",
            " ╱▒▒╱╲▒▒▒╲━━╸",
            "╱▒▒╱▒▒╲▒▒▒╲",
            "╰─╵ ╵  ╵ ╵─╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::WightDrain, EnemyMove::WightChill]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::WightDrain => "Drain",
            EnemyMove::WightChill => "Grave Chill",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::WightDrain => {
                s.damage(7, 1).apply(Status::Strength, -1);
            }
            EnemyMove::WightChill => {
                s.apply(Status::Vulnerable, 2);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::WightChill
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            WightChill => WightDrain,
            _ => {
                if rng.chance(30) {
                    WightChill
                } else {
                    WightDrain
                }
            }
        }
    }
}
