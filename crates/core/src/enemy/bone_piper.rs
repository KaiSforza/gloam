use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct BonePiper;

impl EnemySpec for BonePiper {
    fn kind(&self) -> EnemyKind {
        EnemyKind::BonePiper
    }
    fn name(&self) -> &'static str {
        "Bone Piper"
    }
    fn blurb(&self) -> &'static str {
        "Pipes a tune to strengthen its allies, then shrieks."
    }
    fn hp_range(&self) -> (i32, i32) {
        (30, 34)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╭──╮    ♪",
            " ╱◉▒▒◉╲",
            " ╰╮◦◦╰┯━━╸",
            "╱▒▒▒▒▒▒╲",
            "│▒▒▒▒▒▒│",
            " ╵╵  ╵╵",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::PiperTune, EnemyMove::PiperShriek]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::PiperTune => "Tune",
            EnemyMove::PiperShriek => "Shriek",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::PiperTune => vec![
                BuffAllies {
                    status: Status::Strength,
                    amount: 1,
                },
                Block(6),
            ],
            EnemyMove::PiperShriek => vec![
                Attack { damage: 5, hits: 1 },
                Debuff {
                    status: Status::Frail,
                    amount: 1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::PiperTune
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            PiperTune => PiperShriek,
            _ => {
                if rng.chance(35) {
                    PiperTune
                } else {
                    PiperShriek
                }
            }
        }
    }
}
