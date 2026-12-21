use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct Reliquary;

pub const OPEN: EnemyMove = EnemyMove::new(EnemyKind::Reliquary, 0);
pub const BLAST: EnemyMove = EnemyMove::new(EnemyKind::Reliquary, 1);
pub const CURSE: EnemyMove = EnemyMove::new(EnemyKind::Reliquary, 2);

impl EnemySpec for Reliquary {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Reliquary
    }
    fn name(&self) -> &'static str {
        "The Reliquary"
    }
    fn blurb(&self) -> &'static str {
        "Elite: opens behind a shield, blasts you Weak, and curses your deck with Doubt."
    }
    fn hp_range(&self) -> (i32, i32) {
        (105, 115)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "        ◌      ◆      ◌",
            "      ╔══════╦════╦═════╗",
            "      ║▓◌░▒◌░║▓▒░▒║▓▒░▒▓║",
            "      ║╔════╗║░▒░▓║░▒░▓▒║",
            "      ║║◉░░◉║║◉░◉░║░◉░◉▒║",
            "      ║║░▼▼░║║▓▓▓░║░▓▓▓▒║",
            "      ║╚╦╦╦╦╝║▓░▒░║▓░▒░▓║",
            "      ║▒╵╵╵╵▒║▒░▒▓║▒░▒▓░║",
            "  ▪▪  ║▒░▓▒░▒║▒░▓▒║▒░▓▒░║",
            "  ╶═══╣▒▓░▒░▓║▒⌬░▒║▒▒▒▒░║",
            "  ▪▪  ║▓▒░▒▓░║▒▒▒▒║▓▒░▒▓║",
            "      ║░▒░▓▒░║░▒░▓║░▒░▓▒║",
            "      ╚═╦════╩════╩═══╦═╝",
            "        ║             ║",
            "        ╵             ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Open", |s| {
                s.block(18);
            }),
            MoveDef::new("Spectral Blast", |s| {
                s.damage(8, 2).apply(Status::Weak, 1);
            }),
            MoveDef::new("Curse", |s| {
                s.add_to_discard(CardId::Doubt, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        OPEN
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            OPEN => BLAST,
            BLAST => CURSE,
            _ => OPEN,
        }
    }
}
