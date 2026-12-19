use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveAction, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct CairnKing;

impl EnemySpec for CairnKing {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CairnKing
    }
    fn name(&self) -> &'static str {
        "The Cairn King"
    }
    fn blurb(&self) -> &'static str {
        "Boss: crowns himself in stone, decrees, buries you in landslides, and entombs you every fourth turn."
    }
    fn hp_range(&self) -> (i32, i32) {
        (205, 215)
    }
    /// The icon shown on the map for the whole act, so you know who waits at the end.
    fn icon(&self) -> Option<Icon> {
        // A crenellated crown around a star.
        Some([
            ("▙▄▟", "BBB"),
            ("█\u{f005}█", "BGB"), // star
            ("▟█▙", "BBB"),
        ])
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ▲  ▲  ▲  ▲    ",
            "   ╭──────────╮   ",
            "  ╱▒▒▒▒▒▒▒▒▒▒▒▒╲  ",
            "  │ ◉▒▒▒▒▒▒▒▒◉ │  ",
            "  │▒▒▒╲╱╲╱╲╱▒▒▒│  ",
            " ╭┴────────────┴╮ ",
            "╱▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓╲",
            "│▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓│",
            "╰┬┬┬╯        ╰┬┬┬╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::KingGuard,
            EnemyMove::KingDecree,
            EnemyMove::KingLandslide,
            EnemyMove::KingEntomb,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::KingGuard => "Crown Guard",
            EnemyMove::KingDecree => "Decree",
            EnemyMove::KingLandslide => "Landslide",
            EnemyMove::KingEntomb => "Entomb",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::KingGuard => vec![
                Block(20),
                Buff {
                    status: Status::Thorns,
                    amount: 3,
                },
            ],
            EnemyMove::KingDecree => vec![
                Attack {
                    damage: 14,
                    hits: 1,
                },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::KingLandslide => vec![Attack { damage: 8, hits: 3 }],
            EnemyMove::KingEntomb => vec![
                Attack {
                    damage: 30,
                    hits: 1,
                },
                AddCard {
                    card: CardId::Gnaw,
                    count: 2,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::KingGuard
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        if ctx.turns % 4 == 3 {
            return KingEntomb;
        }
        match ctx.phase() {
            1 => {
                if prev == KingGuard {
                    KingDecree
                } else {
                    KingGuard
                }
            }
            2 => {
                if prev == KingDecree {
                    KingLandslide
                } else {
                    KingDecree
                }
            }
            _ => {
                if prev == KingLandslide && rng.chance(40) {
                    KingDecree
                } else {
                    KingLandslide
                }
            }
        }
    }
    fn on_hurt(&self, c: &mut Combat, i: usize) {
        // A boss gets stronger as it is worn down.
        let e = &c.enemies[i];
        let phase = phase_for(e.hp, e.max_hp);
        if phase > e.phase {
            c.enemies[i].phase = phase;
            c.events.push(Event::PhaseChanged { enemy: i, phase });
            c.apply_status(Combatant::Enemy(i), Status::Strength, 2);
        }
    }
}
