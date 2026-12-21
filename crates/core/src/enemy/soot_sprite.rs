use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::card::CardId;
use crate::seed::Rng;

pub struct SootSprite;

pub const FLIT: EnemyMove = EnemyMove::new(EnemyKind::SootSprite, 0);
pub const SMUDGE: EnemyMove = EnemyMove::new(EnemyKind::SootSprite, 1);

impl EnemySpec for SootSprite {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SootSprite
    }
    fn name(&self) -> &'static str {
        "Soot Sprite"
    }
    fn blurb(&self) -> &'static str {
        "Small and fleeting; flits twice, or smudges your hand with Haze."
    }
    fn hp_range(&self) -> (i32, i32) {
        (20, 24)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            " ⠒  ┏━━━━┓",
            "    ┃░░▒░┃⠔",
            "    ┃◉░◉░┃  ✦",
            "    ┃▓▒░░┃░▒",
            "    ┗━╸ ╺┛ ░▒░",
            "             ▒",
            "      ·",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Flit", |s| {
                s.damage(5, 2);
            }),
            MoveDef::new("Smudge", |s| {
                s.add_to_discard(CardId::Haze, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        FLIT
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            SMUDGE => FLIT,
            _ => {
                if rng.chance(40) {
                    SMUDGE
                } else {
                    FLIT
                }
            }
        }
    }
}
