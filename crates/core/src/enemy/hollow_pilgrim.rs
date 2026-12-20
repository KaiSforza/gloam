use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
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
            "  ╭────╮   ╲╷╱",
            " ╱ ◉  ◉ ╲   │",
            "│  ╰──╯  │  │",
            "│ ▒▒▒▒▒▒ ├──┤",
            "│ ▒░▒░▒░ │  │",
            "╰╲╱╲╱╲╱╲╱╯  ╵",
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::PilgrimChant => {
                s.apply_self(Status::Ritual, 1);
            }
            EnemyMove::PilgrimStrike => {
                s.damage(4, 1);
            }
            _ => {}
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
