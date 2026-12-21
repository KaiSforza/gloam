use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct EmberImp;

pub const SPARK: EnemyMove = EnemyMove::new(EnemyKind::EmberImp, 0);
pub const CACKLE: EnemyMove = EnemyMove::new(EnemyKind::EmberImp, 1);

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
            " ⠒  ╻  ╻",
            "   ┏┻━━┻┓  ⠔",
            "   ┃◉░░◉┃",
            "   ┃░▒░▒┃",
            "  ┏┻━━━━┻━┓",
            "╺━┫▒░▓▒░░▒┃",
            "  ┃░▒░▓▒░░┣━━━╸✦",
            "  ┗━┳━━━┳━┛",
            "    ╹   ╹",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Spark", |s| {
                s.damage(6, 1);
            }),
            MoveDef::new("Cackle", |s| {
                s.apply_self(Status::Strength, 1)
                    .add_to_discard(CardId::Burn, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        SPARK
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            CACKLE => SPARK,
            _ => {
                if rng.chance(40) {
                    CACKLE
                } else {
                    SPARK
                }
            }
        }
    }
}
