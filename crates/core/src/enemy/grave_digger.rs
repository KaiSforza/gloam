use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::card::CardId;
use crate::effect::Script;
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::DiggerChop => {
                s.damage(9, 1);
            }
            EnemyMove::DiggerBury => {
                s.block(8).add_to_discard(CardId::Gnaw, 1);
            }
            EnemyMove::DiggerHeave => {
                s.damage(14, 1);
            }
            _ => {}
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
