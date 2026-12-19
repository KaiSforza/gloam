use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct Reliquary;

impl EnemySpec for Reliquary {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Reliquary
    }
    fn name(&self) -> &'static str {
        "The Reliquary"
    }
    fn blurb(&self) -> &'static str {
        "Elite: opens behind a shield, blasts you Weak, and curses your deck with Doubt."
    }
    fn hp_range(&self) -> (i32, i32) {
        (105, 115)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╭──┬──╮",
            "  ╱▒▒▒│▒▒▒╲",
            "╔═╧═══╧═══╧═╗",
            "║▒┌───────┐▒║",
            "║▒││▓ ◉ ▓││▒║",
            "║▒└───────┘▒║",
            "╚═╤═══════╤═╝",
            "  ╵       ╵",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::ReliquaryOpen,
            EnemyMove::ReliquaryBlast,
            EnemyMove::ReliquaryCurse,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::ReliquaryOpen => "Open",
            EnemyMove::ReliquaryBlast => "Spectral Blast",
            EnemyMove::ReliquaryCurse => "Curse",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::ReliquaryOpen => vec![Block(18)],
            EnemyMove::ReliquaryBlast => vec![
                Attack { damage: 8, hits: 2 },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::ReliquaryCurse => vec![AddCard {
                card: CardId::Doubt,
                count: 2,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::ReliquaryOpen
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            ReliquaryOpen => ReliquaryBlast,
            ReliquaryBlast => ReliquaryCurse,
            _ => ReliquaryOpen,
        }
    }
}
