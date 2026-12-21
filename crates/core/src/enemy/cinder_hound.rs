use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct CinderHound;

pub const HOWL: EnemyMove = EnemyMove::new(EnemyKind::CinderHound, 0);
pub const BITE: EnemyMove = EnemyMove::new(EnemyKind::CinderHound, 1);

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
            "              ⠔   ⠒  ⠢",
            "           ┏━━━━━━━━━━━━┓",
            "     ╻  ╻  ┃▓░▒░▓▒░▒▓░▒░┃⠒",
            "    ┏┻━━┻━━┫▒░▒╲░▒░╲▒░▒▓┃ ⠔",
            "┏━━━┫▒◉░◉░░┃▒░▓▒╲▒▓░╲░▓▒┃",
            "┃▪░▒┃░░░░░░┃▒▓░▒░╲▒░▒╲░▒┃",
            "┃░▓░┃▒░▒░▒░┃▓▒░✦▓░▒░▓▒░▒┣┓",
            "┗━━━┻━┳━━┳━┻━━━━━━┳━━━┳━┛┗╸",
            "      ┃  ┃        ┃   ┃",
            "      ┃  ┃        ┃   ┃",
            "      ╹  ╹        ╹   ╹",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Howl", |s| {
                s.apply_self(Status::Strength, 2)
                    .add_to_discard(CardId::Burn, 1);
            }),
            MoveDef::new("Bite", |s| {
                s.damage(9, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        HOWL
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            HOWL => BITE,
            _ => {
                if rng.chance(30) {
                    HOWL
                } else {
                    BITE
                }
            }
        }
    }
}
