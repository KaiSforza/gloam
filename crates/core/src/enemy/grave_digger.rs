use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::card::CardId;
use crate::seed::Rng;

pub struct GraveDigger;

impl EnemySpec for GraveDigger {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GraveDigger
    }
    fn name(&self) -> &'static str {
        "Grave Digger"
    }
    fn blurb(&self) -> &'static str {
        "Chops, buries your hand in Gnaw, then heaves a heavy blow."
    }
    fn hp_range(&self) -> (i32, i32) {
        (40, 46)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "     ╭───╮     ▄▄",
            "    ╱▓▓◉▓▓╲   ▐██▌",
            "   │▒▒▒▒▒▒▒│    │",
            " ╷ ╰╮▒▒▒▒▒╭╯    │",
            "╭┴╮━┥▒▓▓▒▒┝━━━━─╯",
            "╰─╯ ╰╵───╵╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::DiggerChop,
            EnemyMove::DiggerBury,
            EnemyMove::DiggerHeave,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::DiggerChop => "Chop",
            EnemyMove::DiggerBury => "Bury",
            EnemyMove::DiggerHeave => "Heave",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::DiggerChop => vec![Attack { damage: 9, hits: 1 }],
            EnemyMove::DiggerBury => vec![
                Block(8),
                AddCard {
                    card: CardId::Gnaw,
                    count: 1,
                },
            ],
            EnemyMove::DiggerHeave => vec![Attack {
                damage: 14,
                hits: 1,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::DiggerChop
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            DiggerChop => DiggerBury,
            DiggerBury => DiggerHeave,
            _ => DiggerChop,
        }
    }
}
