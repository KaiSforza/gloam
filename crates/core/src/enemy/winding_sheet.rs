use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct WindingSheet;

impl EnemySpec for WindingSheet {
    fn kind(&self) -> EnemyKind {
        EnemyKind::WindingSheet
    }
    fn name(&self) -> &'static str {
        "Winding Sheet"
    }
    fn blurb(&self) -> &'static str {
        "Wraps you Frail and Weak, then smothers."
    }
    fn hp_range(&self) -> (i32, i32) {
        (26, 30)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╭────╮",
            "  ╱╱▒▒▒╱▒╲",
            " │╱▓◉▓◉▓╱│",
            " │▒╱▒▒▒╱▒│",
            "╱▒╱▒▒▒╱▒▒╲",
            "╰╵─╵─╵─╵─╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::SheetWrap, EnemyMove::SheetSmother]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::SheetWrap => "Wrap",
            EnemyMove::SheetSmother => "Smother",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::SheetWrap => {
                s.apply(Status::Frail, 2).apply(Status::Weak, 1);
            }
            EnemyMove::SheetSmother => {
                s.damage(9, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::SheetWrap
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            SheetWrap => SheetSmother,
            _ => {
                if rng.chance(30) {
                    SheetWrap
                } else {
                    SheetSmother
                }
            }
        }
    }
}
