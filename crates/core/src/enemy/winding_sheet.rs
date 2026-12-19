use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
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
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::SheetWrap => vec![
                Debuff {
                    status: Status::Frail,
                    amount: 2,
                },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::SheetSmother => vec![Attack { damage: 9, hits: 1 }],
            _ => vec![],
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
