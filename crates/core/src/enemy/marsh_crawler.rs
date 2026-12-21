use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct MarshCrawler;

pub const GNAW: EnemyMove = EnemyMove::new(EnemyKind::MarshCrawler, 0);
pub const SPIT: EnemyMove = EnemyMove::new(EnemyKind::MarshCrawler, 1);

impl EnemySpec for MarshCrawler {
    fn kind(&self) -> EnemyKind {
        EnemyKind::MarshCrawler
    }
    fn name(&self) -> &'static str {
        "Marsh Crawler"
    }
    fn blurb(&self) -> &'static str {
        "Spits at you to leave you Vulnerable, then gnaws."
    }
    fn hp_range(&self) -> (i32, i32) {
        (24, 28)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ◦     ◦  ▲    ▲    ▲",
            "   ╲   ╱╭────┬─────┬────╮",
            "   ╭────┤▒░▒▒│▒░▒▒░│▒░▒▒│",
            "   │╲▒░╱│░▒░▒│░▒░▒▒│░▒░▒│",
            "   │░◉◉▒│░▒░░│░▒░░▒│░▒░░│",
            "   │▼▲▼▲│▒░▒░│▒░▒░▒│▒░▒░│",
            "   ╰┬──┬┴──┬─┴─┬─┬─┴─┬─┬╯",
            "    │  │   │   │ │   │ │",
            "    ╵  ╵   ╵   ╵ ╵   ╵ ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Gnaw", |s| {
                s.damage(7, 1);
            }),
            MoveDef::new("Spit", |s| {
                s.damage(2, 1).apply(Status::Vulnerable, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(50) { SPIT } else { GNAW }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == SPIT || rng.chance(40) {
            GNAW
        } else {
            SPIT
        }
    }
}
