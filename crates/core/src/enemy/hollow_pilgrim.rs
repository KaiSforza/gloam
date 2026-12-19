use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct HollowPilgrim;

impl EnemySpec for HollowPilgrim {
    fn kind(&self) -> EnemyKind {
        EnemyKind::HollowPilgrim
    }
    fn name(&self) -> &'static str {
        "Hollow Pilgrim"
    }
    fn blurb(&self) -> &'static str {
        "Chants once, then gains Strength every turn."
    }
    fn hp_range(&self) -> (i32, i32) {
        (36, 42)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "      ╭────╮",
            "     ╱ ◉  ◉ ╲",
            "    │  ╰──╯  │",
            "    │ ▒▒▒▒▒▒ │",
            "    │ ▒▒▒▒▒▒ │",
            "    ╰╲╱╲╱╲╱╲╱╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::PilgrimChant, EnemyMove::PilgrimStrike]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::PilgrimChant => "Chant",
            EnemyMove::PilgrimStrike => "Strike",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::PilgrimChant => vec![Buff {
                status: Status::Ritual,
                amount: 1,
            }],
            EnemyMove::PilgrimStrike => vec![Attack { damage: 4, hits: 1 }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        PilgrimChant
    }
    fn next_move(&self, _prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        PilgrimStrike
    }
}
