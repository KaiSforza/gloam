use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct CairnCrawler;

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
            "       ▲▲",
            "    ╭──┴┴──╮",
            "   ╭┴─┬──┬─┴╮",
            "  ╭┴▓▓◉▓▓◉▓▓┴╮",
            "◂─┤═══╧══╧═══├─▸",
            "  ╰┬─┬────┬─┬╯",
            "   ╵ ╵    ╵ ╵",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::CairnHarden, EnemyMove::CairnHeave]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::CairnHarden => "Harden",
            EnemyMove::CairnHeave => "Heave",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::CairnHarden => vec![
                Block(10),
                Buff {
                    status: Status::Thorns,
                    amount: 1,
                },
            ],
            EnemyMove::CairnHeave => vec![Attack {
                damage: 13,
                hits: 1,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::CairnHarden
    }
    /// With the King, the last Crawler opens with Heave so the two do not harden together.
    fn opening_move(&self, lineup: &[EnemyKind], slot: usize, rng: &mut Rng) -> EnemyMove {
        let last = lineup.iter().rposition(|&k| k == EnemyKind::CairnCrawler);
        if lineup.contains(&EnemyKind::CairnKing) && last == Some(slot) {
            EnemyMove::CairnHeave
        } else {
            self.first_move(rng)
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            CairnHarden => CairnHeave,
            _ => CairnHarden,
        }
    }
}
