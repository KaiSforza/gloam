use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct GravelGhoul;

impl EnemySpec for GravelGhoul {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GravelGhoul
    }
    fn name(&self) -> &'static str {
        "Gravel Ghoul"
    }
    fn blurb(&self) -> &'static str {
        "Claws, then gorges to grow stronger behind a little Block."
    }
    fn hp_range(&self) -> (i32, i32) {
        (42, 48)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╭──────╮",
            " ╱▓╲──╱▓▓▓╲",
            " │▓◉▓▓▓◉▓▓│",
            "╭┴▒╲╱╲╱▒▒▒┴╮",
            "│▒─┬──┬─▒▒▒▒│",
            "│▒▒╧──╧─▒▒▒▒│",
            "╰┬┬╯    ╰┬┬╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::GhoulClaw, EnemyMove::GhoulGorge]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::GhoulClaw => "Claw",
            EnemyMove::GhoulGorge => "Gorge",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::GhoulClaw => {
                s.damage(10, 1);
            }
            EnemyMove::GhoulGorge => {
                s.apply_self(Status::Strength, 1).block(6);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::GhoulClaw
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            GhoulGorge => GhoulClaw,
            _ => {
                if rng.chance(35) {
                    GhoulGorge
                } else {
                    GhoulClaw
                }
            }
        }
    }
}
