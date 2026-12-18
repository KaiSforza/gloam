use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct CinderHound;

impl EnemySpec for CinderHound {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CinderHound
    }
    fn name(&self) -> &'static str {
        "Cinder Hound"
    }
    fn blurb(&self) -> &'static str {
        "Howls to grow stronger and burn your deck, then bites twice."
    }
    fn hp_range(&self) -> (i32, i32) {
        (46, 52)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ▲   ▲▲   ▲  ",
            "  ╱╲      ╱╲  ",
            " ╱▒▒╲╭──╮╱▒▒╲ ",
            " │▒▒▒│◉◉│▒▒▒│ ",
            " ╰╮▒▒╰┬┬╯▒▒╭╯ ",
            "  ╰┬┬╯╵╵╰┬┬╯  ",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::CinderHowl, EnemyMove::CinderBite]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::CinderHowl => "Howl",
            EnemyMove::CinderBite => "Bite",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::CinderHowl => vec![
                Buff {
                    status: Status::Strength,
                    amount: 3,
                },
                AddCard {
                    card: CardId::Burn,
                    count: 1,
                },
            ],
            EnemyMove::CinderBite => vec![Attack { damage: 9, hits: 2 }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::CinderHowl
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            CinderHowl => CinderBite,
            _ => {
                if rng.chance(30) {
                    CinderHowl
                } else {
                    CinderBite
                }
            }
        }
    }
}
