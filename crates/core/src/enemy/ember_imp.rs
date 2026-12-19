use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct EmberImp;

impl EnemySpec for EmberImp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::EmberImp
    }
    fn name(&self) -> &'static str {
        "Ember Imp"
    }
    fn blurb(&self) -> &'static str {
        "Sparks, or cackles to grow stronger and toss a Burn into your deck."
    }
    fn hp_range(&self) -> (i32, i32) {
        (24, 28)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            " ▲       ▲",
            "╱▓╲─────╱▓╲",
            "│▓◉▓▓▓▓▓◉▓│",
            "╰╮▓▒▒▒▒▒▓╭╯",
            " ╵╵     ╵╵",
            "    · ·",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::ImpSpark, EnemyMove::ImpCackle]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::ImpSpark => "Spark",
            EnemyMove::ImpCackle => "Cackle",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::ImpSpark => vec![Attack { damage: 6, hits: 1 }],
            EnemyMove::ImpCackle => vec![
                Buff {
                    status: Status::Strength,
                    amount: 1,
                },
                AddCard {
                    card: CardId::Burn,
                    count: 1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::ImpSpark
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            ImpCackle => ImpSpark,
            _ => {
                if rng.chance(40) {
                    ImpCackle
                } else {
                    ImpSpark
                }
            }
        }
    }
}
