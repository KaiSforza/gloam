use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct GaleHarrier;

impl EnemySpec for GaleHarrier {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GaleHarrier
    }
    fn name(&self) -> &'static str {
        "Gale Harrier"
    }
    fn blurb(&self) -> &'static str {
        "Screeches you Frail and Vulnerable, then dives three times."
    }
    fn hp_range(&self) -> (i32, i32) {
        (38, 44)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "╲╲╲    ╱╱╱",
            "╲╲╲╭──╮╱╱╱",
            " ╲╲│◉◉│╱╱ ",
            "  ╲╰▒▒╯╱  ",
            "    ▒▒    ",
            "    ╵╵    ",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::HarrierScreech, EnemyMove::HarrierDive]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::HarrierScreech => "Screech",
            EnemyMove::HarrierDive => "Dive",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::HarrierScreech => vec![
                Debuff {
                    status: Status::Frail,
                    amount: 2,
                },
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
            ],
            EnemyMove::HarrierDive => vec![Attack { damage: 6, hits: 3 }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::HarrierScreech
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            HarrierScreech => HarrierDive,
            _ => {
                if rng.chance(30) {
                    HarrierScreech
                } else {
                    HarrierDive
                }
            }
        }
    }
}
