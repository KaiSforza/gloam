use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct CairnCrawler;

pub const HARDEN: EnemyMove = EnemyMove::new(EnemyKind::CairnCrawler, 0);
pub const HEAVE: EnemyMove = EnemyMove::new(EnemyKind::CairnCrawler, 1);

impl EnemySpec for CairnCrawler {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CairnCrawler
    }
    fn name(&self) -> &'static str {
        "Cairn Crawler"
    }
    fn blurb(&self) -> &'static str {
        "A heap of grave stones: hardens with Thorns, then heaves."
    }
    fn hp_range(&self) -> (i32, i32) {
        (44, 50)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "            ◦       ·",
            "       ╔═════════╗",
            "╔══════╣▓▓░▒▓▓▓▒▓╠═══════╗",
            "║▓◉▒▓◉░║▓▓▒╲▓░▒▓▓║▓▓▒▓▓░▒║",
            "║░░▪▪░▒║░▒▓▓╲▒▓▓░║░▒▓⌬▓▒▓║",
            "║▒▄▀▄▀▓║▒▓▒▒░▓▓▓▒║▒▓▓░▒▓▓║",
            "╚╦════╦╩═══╦═════╩═══╦═══╝",
            " ║    ║    ║         ║",
            " ╵    ╵    ╵         ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Harden", |s| {
                s.block(10).apply_self(Status::Thorns, 1);
            }),
            MoveDef::new("Heave", |s| {
                s.damage(13, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        HARDEN
    }
    /// With the King, the last Crawler opens with Heave so the two do not harden together.
    fn opening_move(&self, lineup: &[EnemyKind], slot: usize, rng: &mut Rng) -> EnemyMove {
        let last = lineup.iter().rposition(|&k| k == EnemyKind::CairnCrawler);
        if lineup.contains(&EnemyKind::CairnKing) && last == Some(slot) {
            HEAVE
        } else {
            self.first_move(rng)
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            HARDEN => HEAVE,
            _ => HARDEN,
        }
    }
}
