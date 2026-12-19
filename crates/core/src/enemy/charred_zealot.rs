use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct CharredZealot;

impl EnemySpec for CharredZealot {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CharredZealot
    }
    fn name(&self) -> &'static str {
        "Charred Zealot"
    }
    fn blurb(&self) -> &'static str {
        "Works itself into a fervour that grows its Strength every turn, then smites."
    }
    fn hp_range(&self) -> (i32, i32) {
        (48, 54)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╭────╮",
            " ╱▓▓▓▓▓▓╲",
            " │▓◉──◉▓│",
            "╱▓▓▒╲╱▒▓▓╲",
            "│▓▓╱✦╲▓▓▓│",
            "╰╵─╵──╵─╵╯",
            "  ·   ˙",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::ZealotFervor, EnemyMove::ZealotSmite]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::ZealotFervor => "Fervor",
            EnemyMove::ZealotSmite => "Smite",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::ZealotFervor => vec![Buff {
                status: Status::Ritual,
                amount: 2,
            }],
            EnemyMove::ZealotSmite => vec![Attack { damage: 9, hits: 1 }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::ZealotFervor
    }
    fn next_move(&self, _prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        ZealotSmite
    }
}
