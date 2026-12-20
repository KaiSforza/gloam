use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct HailWisp;

impl EnemySpec for HailWisp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::HailWisp
    }
    fn name(&self) -> &'static str {
        "Hail Wisp"
    }
    fn blurb(&self) -> &'static str {
        "Chills you frail behind a shield, then pelts three times."
    }
    fn hp_range(&self) -> (i32, i32) {
        (30, 36)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            " ◦   ◦   ◦",
            " ╭───────╮",
            "╱░╲◉░░░◉╱░╲",
            "╲░░╲░░░╱░░╱",
            " ╰╲░╱░╲░╱╯",
            "   ╵   ╵",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::HailChill, EnemyMove::HailPelt]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::HailChill => "Chill",
            EnemyMove::HailPelt => "Pelt",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::HailChill => {
                s.block(8).apply(Status::Frail, 2);
            }
            EnemyMove::HailPelt => {
                s.damage(4, 3);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::HailChill
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            HailChill => HailPelt,
            _ => {
                if rng.chance(35) {
                    HailChill
                } else {
                    HailPelt
                }
            }
        }
    }
}
