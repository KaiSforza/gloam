use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct BonePiper;

pub const TUNE: EnemyMove = EnemyMove::new(EnemyKind::BonePiper, 0);
pub const SHRIEK: EnemyMove = EnemyMove::new(EnemyKind::BonePiper, 1);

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
            " ◦   ╔════╗",
            "·    ║◉░░◉║",
            "  ◌  ║░▼▼░║",
            "▀·▀▀▀╚╦╦╦╦╝",
            "      ║║║║",
            "    ╔═╩╩╩╩═════╗",
            "    ║▒▒░▓▒▓░▓▒▒║",
            "    ║▓░▓▒⌬░▓▒▓░║",
            "    ║░▓▒▓░▓▒▒░▓║",
            "    ╚═╦══╴ ╶══╦╝",
            "      ╵       ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Tune", |s| {
                s.apply_allies(Status::Strength, 1).block(6);
            }),
            MoveDef::new("Shriek", |s| {
                s.damage(5, 1).apply(Status::Frail, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        TUNE
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            TUNE => SHRIEK,
            _ => {
                if rng.chance(35) {
                    TUNE
                } else {
                    SHRIEK
                }
            }
        }
    }
}
