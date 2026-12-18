use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;

pub struct GutterRat;

impl EnemySpec for GutterRat {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GutterRat
    }
    fn name(&self) -> &'static str {
        "Gutter Rat"
    }
    fn blurb(&self) -> &'static str {
        "Steals a card from your draw pile. Kill it to get the card back."
    }
    fn hp_range(&self) -> (i32, i32) {
        (6, 9)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ╭╮  ╭╮",
            "   ╭╯╰──╯╰╮",
            "  ╭╯ ◉  ◉ ╰──╮",
            "  ╰──╮  ▼  ╭╯╰━",
            "     ╰╮╭╮╭╮╱",
            "      ╰╯╰╯╰╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::RatNibble, EnemyMove::RatSteal]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::RatNibble => "Nibble",
            EnemyMove::RatSteal => "Steal",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::RatNibble => vec![Attack { damage: 3, hits: 1 }],
            EnemyMove::RatSteal => vec![Attack { damage: 1, hits: 1 }, Steal],
            _ => vec![],
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(60) { RatSteal } else { RatNibble }
    }
    fn next_move(&self, _prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if ctx.holding || !rng.chance(40) {
            RatNibble
        } else {
            RatSteal
        }
    }
}
