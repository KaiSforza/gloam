use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct RotHound;

impl EnemySpec for RotHound {
    fn kind(&self) -> EnemyKind {
        EnemyKind::RotHound
    }
    fn name(&self) -> &'static str {
        "Rot Hound"
    }
    fn blurb(&self) -> &'static str {
        "Fast and mean; howls to grow stronger."
    }
    fn hp_range(&self) -> (i32, i32) {
        (28, 32)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ╱╲    ╱╲",
            "   ╱  ╲──╱  ╲",
            "  │ ◉    ◉   ╰───╮",
            "  │     ▼      │ │",
            "  ╰╮╭╮╭╮╭╮╭╮╭──╯",
            "   ╰╯╰╯╰╯╰╯╰╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::HoundLunge, EnemyMove::HoundHowl]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::HoundLunge => "Lunge",
            EnemyMove::HoundHowl => "Howl",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::HoundLunge => vec![Attack { damage: 3, hits: 2 }],
            EnemyMove::HoundHowl => vec![
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
                Buff {
                    status: Status::Strength,
                    amount: 1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(70) {
            HoundLunge
        } else {
            HoundHowl
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == HoundHowl || !rng.chance(40) {
            HoundLunge
        } else {
            HoundHowl
        }
    }
}
