use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;

pub struct BogWisp;

impl EnemySpec for BogWisp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::BogWisp
    }
    fn name(&self) -> &'static str {
        "Bog Wisp"
    }
    fn blurb(&self) -> &'static str {
        "Flickers behind a shield, then zaps."
    }
    fn hp_range(&self) -> (i32, i32) {
        (8, 11)
    }
    fn art(&self) -> &'static [&'static str] {
        &["  ╭─╮", " ╭╯ ╰╮", "░│◉ ◉│░", " ╰╮ ╭╯", "  ╰╮░", "   ╰╮ ·"]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::WispFlicker, EnemyMove::WispZap]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::WispFlicker => "Flicker",
            EnemyMove::WispZap => "Zap",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::WispFlicker => {
                s.block(6);
            }
            EnemyMove::WispZap => {
                s.damage(4, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(50) { WispFlicker } else { WispZap }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == WispFlicker || rng.chance(50) {
            WispZap
        } else {
            WispFlicker
        }
    }
}
