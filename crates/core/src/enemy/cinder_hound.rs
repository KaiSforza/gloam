use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::card::CardId;
use crate::effect::Script;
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
            "   ▲   ·   ▲",
            "  ╱╲╲─────╱╱╲",
            " ╱▓▓▒◉▓▓▓◉▒▓▓╲",
            "│▓▓╱▓▓╲▼╱▓▓╲▓▓│",
            "╰╮▓╲──╯ ╰──╱▓╭╯",
            " ╰┬╯ ·   · ╰┬╯",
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::CinderHowl => {
                s.apply_self(Status::Strength, 3)
                    .add_to_discard(CardId::Burn, 1);
            }
            EnemyMove::CinderBite => {
                s.damage(9, 2);
            }
            _ => {}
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
