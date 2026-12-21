use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct CoffinMimic;

pub const SNAP: EnemyMove = EnemyMove::new(EnemyKind::CoffinMimic, 0);
pub const LID: EnemyMove = EnemyMove::new(EnemyKind::CoffinMimic, 1);

impl EnemySpec for CoffinMimic {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CoffinMimic
    }
    fn name(&self) -> &'static str {
        "Coffin Mimic"
    }
    fn blurb(&self) -> &'static str {
        "Snaps shut on you, then locks its lid and grows Thorns."
    }
    fn hp_range(&self) -> (i32, i32) {
        (48, 54)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "           ╔═════════╗",
            "           ╱▒▓▒▓▒▓▓░▒║",
            "   ▓▓◉▓▓◉ ╱ ▓▓░▒▓▒▓▒▓║",
            "   ▓▄▀▄▀▄╱  ▒▓▒▓▓░▒▓▒║",
            "   ╔═════════════════╣",
            "▒▒▒║▒▓▓░▒▓▒▓▒▓▓░▒╲▒▓▒║",
            "   ║▓▒▓·▓▓░▒⌬▒▓▒▓▓░▒▓║",
            "   ║▓░▒▓▒▓▒▓▓░▒▓▒▓▒▓▓║",
            "   ╚══╦═══╦═════╦══╦═╝",
            "      ╵   ╵     ╵  ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Snap", |s| {
                s.damage(14, 1);
            }),
            MoveDef::new("Lid Shut", |s| {
                s.block(12).apply_self(Status::Thorns, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        LID
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match prev {
            LID => SNAP,
            _ => {
                if rng.chance(40) {
                    LID
                } else {
                    SNAP
                }
            }
        }
    }
}
