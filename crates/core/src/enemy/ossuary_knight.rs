use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct OssuaryKnight;

pub const GUARD: EnemyMove = EnemyMove::new(EnemyKind::OssuaryKnight, 0);
pub const CLEAVE: EnemyMove = EnemyMove::new(EnemyKind::OssuaryKnight, 1);
pub const FLURRY: EnemyMove = EnemyMove::new(EnemyKind::OssuaryKnight, 2);

impl EnemySpec for OssuaryKnight {
    fn kind(&self) -> EnemyKind {
        EnemyKind::OssuaryKnight
    }
    fn name(&self) -> &'static str {
        "Ossuary Knight"
    }
    fn blurb(&self) -> &'static str {
        "Elite: raises a shield and grows stronger, then cleaves and flurries."
    }
    fn hp_range(&self) -> (i32, i32) {
        (100, 110)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "                     ╱▓╲",
            "    ╔══════╗         ║▓║",
            "    ║◉░░◉░░║         ║▓║",
            "    ║░▼▼░░░║         ║▓║",
            "    ╚╦╦╦╦╦╦╝         ║▓║",
            "  ╔══╩╩╩╩╩╩═══════╗  ║▓║",
            "  ║╔═══╗░░░░░░░░░░║  ║▓║",
            "  ║║▒⌬▒║╱▓▓▓▓▓▓▓▓▓║  ╚╦╝",
            "  ║║▓▒▓║░░░░░░⌬░░░╠═══╣",
            "  ║╚═══╝▓▓▓╲▓▓▓▓▓▓║   ║",
            "  ║░░░░░░░░░░░░░░░║ ╔═╩═╗",
            "  ╚══╦═════════╦══╝ ╵   ╵",
            "     ║         ║",
            "     ║         ║",
            "     ╵         ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Raise Shield", |s| {
                s.block(16).apply_self(Status::Strength, 2);
            }),
            MoveDef::new("Cleave", |s| {
                s.damage(18, 1);
            }),
            MoveDef::new("Flurry", |s| {
                s.damage(6, 3);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        GUARD
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            GUARD => CLEAVE,
            CLEAVE => FLURRY,
            _ => GUARD,
        }
    }
}
