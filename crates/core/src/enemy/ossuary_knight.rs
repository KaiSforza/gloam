use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct OssuaryKnight;

impl EnemySpec for OssuaryKnight {
    fn kind(&self) -> EnemyKind {
        EnemyKind::OssuaryKnight
    }
    fn name(&self) -> &'static str {
        "Ossuary Knight"
    }
    fn blurb(&self) -> &'static str {
        "Elite: raises a shield and grows stronger, then cleaves and flurries."
    }
    fn hp_range(&self) -> (i32, i32) {
        (100, 110)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╔────╗",
            "  ╱▓▓▓▓▓▓╲",
            "  │▓◉──◉▓│",
            "╭─┴──┬───┴─╮",
            "│╭──╮╞══╡▒▒│",
            "││╋ │╞══╡▒▒│",
            "╰┴──┴┴──┴──╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::KnightGuard,
            EnemyMove::KnightCleave,
            EnemyMove::KnightFlurry,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::KnightGuard => "Raise Shield",
            EnemyMove::KnightCleave => "Cleave",
            EnemyMove::KnightFlurry => "Flurry",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::KnightGuard => {
                s.block(16).apply_self(Status::Strength, 2);
            }
            EnemyMove::KnightCleave => {
                s.damage(18, 1);
            }
            EnemyMove::KnightFlurry => {
                s.damage(6, 3);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::KnightGuard
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            KnightGuard => KnightCleave,
            KnightCleave => KnightFlurry,
            _ => KnightGuard,
        }
    }
}
