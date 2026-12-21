use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct CinderColossus;

pub const STOKE: EnemyMove = EnemyMove::new(EnemyKind::CinderColossus, 0);
pub const EMBERS: EnemyMove = EnemyMove::new(EnemyKind::CinderColossus, 1);
pub const STOMP: EnemyMove = EnemyMove::new(EnemyKind::CinderColossus, 2);

impl EnemySpec for CinderColossus {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CinderColossus
    }
    fn name(&self) -> &'static str {
        "Cinder Colossus"
    }
    fn blurb(&self) -> &'static str {
        "Elite: stokes its fires for Thorns, rains Embers, and stomps you vulnerable."
    }
    fn hp_range(&self) -> (i32, i32) {
        (150, 160)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "      ┏━━━━━┓         ⠒",
            "      ┃░◉░◉▒┃  ✦   ·",
            "      ┃░▒░▒░┃     ✦",
            "    ┏━┻━━━━━┻━━━━━━━┓",
            "┏━━┓┃▓░▒▓▓▒▓█▓░▒▓▓▒▓┃┏━━┓",
            "┃▒▓┃┃▒▓█▓╲▒▓▓▒▓█▓░▒▓┃┃▒▓┃",
            "┃▒▓┃┃▒▓▓▒▓╲▓░▒▓▓▒▓█▓┃┃▒▓┃",
            "┃█▓┃┃█▓░▒▓▓╱▓█▓✦▒▓▓▒┃┃█▓┃",
            "┃▓▒┃┃▓▒▓█▓░▒╱▓▒▓█▓░▒┃┃▓▒┃",
            "┃░▒┃┃░▒▓▓▒▓█▓░▒▓▓▒▓█┃┃░▒┃",
            "┗━━┛┗━━━┳━━━━━━━┳━━━┛┗━━┛",
            "        ┃       ┃",
            "        ┃       ┃",
            "      ▓▓╹▓▓   ▓▓╹▓▓",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Stoke", |s| {
                s.block(15).apply_self(Status::Thorns, 3);
            }),
            MoveDef::new("Embers", |s| {
                s.damage(8, 1).add_to_discard(CardId::Burn, 2);
            }),
            MoveDef::new("Stomp", |s| {
                s.damage(20, 1).apply(Status::Vulnerable, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        STOKE
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            STOKE => EMBERS,
            EMBERS => STOMP,
            _ => STOKE,
        }
    }
}
