use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::card::CardId;
use crate::effect::Script;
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::ReliquaryOpen => {
                s.block(18);
            }
            EnemyMove::ReliquaryBlast => {
                s.damage(8, 2).apply(Status::Weak, 1);
            }
            EnemyMove::ReliquaryCurse => {
                s.add_to_discard(CardId::Doubt, 2);
            }
            _ => {}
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
