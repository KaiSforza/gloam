use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct TombWight;

impl EnemySpec for TombWight {
    fn kind(&self) -> EnemyKind {
        EnemyKind::TombWight
    }
    fn name(&self) -> &'static str {
        "Tomb Wight"
    }
    fn blurb(&self) -> &'static str {
        "Drains your Strength with every blow, or chills you Vulnerable."
    }
    fn hp_range(&self) -> (i32, i32) {
        (36, 42)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╭───╮",
            "  ╱▓▓▓▓▓╲",
            " │▓▓◉▓▓▓▓│",
            " ╱▒▒╱╲▒▒▒╲━━╸",
            "╱▒▒╱▒▒╲▒▒▒╲",
            "╰─╵ ╵  ╵ ╵─╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::WightDrain, EnemyMove::WightChill]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::WightDrain => "Drain",
            EnemyMove::WightChill => "Grave Chill",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::WightDrain => vec![
                Attack { damage: 7, hits: 1 },
                Debuff {
                    status: Status::Strength,
                    amount: -1,
                },
            ],
            EnemyMove::WightChill => vec![Debuff {
                status: Status::Vulnerable,
                amount: 2,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::WightChill
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            WightChill => WightDrain,
            _ => {
                if rng.chance(30) {
                    WightChill
                } else {
                    WightDrain
                }
            }
        }
    }
}
