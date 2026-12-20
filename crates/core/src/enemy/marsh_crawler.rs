use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct MarshCrawler;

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
            "╲╲╲  ╭───────╮  ╱╱╱",
            " ╲╲╲╱◉▒▒▒▒▒▒▒◉╲╱╱╱",
            "╭──╯│▒▒▒▒▒▒▒▒▒│╰──╮",
            "╰╮  ╰╮   ◦   ╭╯  ╭╯",
            " ╵   ╰╴     ╶╯   ╵",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::CrawlerGnaw, EnemyMove::CrawlerSpit]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::CrawlerGnaw => "Gnaw",
            EnemyMove::CrawlerSpit => "Spit",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::CrawlerGnaw => vec![Attack { damage: 7, hits: 1 }],
            EnemyMove::CrawlerSpit => vec![
                Attack { damage: 2, hits: 1 },
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(50) {
            CrawlerSpit
        } else {
            CrawlerGnaw
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == CrawlerSpit || rng.chance(40) {
            CrawlerGnaw
        } else {
            CrawlerSpit
        }
    }
}
