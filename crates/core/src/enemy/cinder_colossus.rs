use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::card::CardId;
use crate::seed::Rng;
use crate::status::Status;

pub struct CinderColossus;

impl EnemySpec for CinderColossus {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CinderColossus
    }
    fn name(&self) -> &'static str {
        "Cinder Colossus"
    }
    fn blurb(&self) -> &'static str {
        "Elite: stokes its fires for Thorns, rains Embers, and stomps you vulnerable."
    }
    fn hp_range(&self) -> (i32, i32) {
        (150, 160)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ▲  ·▲▲▲▲·  ▲",
            "   ╭────────────╮",
            "  ╱▓▓╲──╮▒▒╭──╱▓▓╲",
            "  │▓▓◉▓▓╲▒▒╱▓▓◉▓▓│",
            " ◂┤▓▓▓╲▒▒▒▒▒▒╱▓▓▓├▸",
            "◂─┤▓▓╱▒▓▓▓▓▓▓▒╲▓▓├─▸",
            "  │▓▓╲▒▒▓▓▓▓▒▒╱▓▓│",
            "  ╰┬┬┬╯      ╰┬┬┬╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::ColossusStoke,
            EnemyMove::ColossusEmbers,
            EnemyMove::ColossusStomp,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::ColossusStoke => "Stoke",
            EnemyMove::ColossusEmbers => "Embers",
            EnemyMove::ColossusStomp => "Stomp",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::ColossusStoke => vec![
                Block(15),
                Buff {
                    status: Status::Thorns,
                    amount: 3,
                },
            ],
            EnemyMove::ColossusEmbers => vec![
                Attack { damage: 8, hits: 1 },
                AddCard {
                    card: CardId::Burn,
                    count: 2,
                },
            ],
            EnemyMove::ColossusStomp => vec![
                Attack {
                    damage: 20,
                    hits: 1,
                },
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::ColossusStoke
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            ColossusStoke => ColossusEmbers,
            ColossusEmbers => ColossusStomp,
            _ => ColossusStoke,
        }
    }
}
