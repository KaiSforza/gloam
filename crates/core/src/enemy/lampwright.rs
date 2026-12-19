use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveAction, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct Lampwright;

impl EnemySpec for Lampwright {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Lampwright
    }
    fn name(&self) -> &'static str {
        "The Lampwright"
    }
    fn blurb(&self) -> &'static str {
        "Boss: snuffs your strength, slicks the floor, flares, and every fourth turn blazes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (104, 112)
    }
    /// The icon shown on the map for the whole act, so you know who waits at the end.
    fn icon(&self) -> Option<Icon> {
        // A pointed lamp.
        Some([
            ("▗▲▖", "BGB"),
            ("▐\u{f0eb}▌", "BGB"), // lightbulb
            (" ▀ ", " B "),
        ])
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ▲  ▲    ",
            " ╭────────╮ ",
            " │ ◉▒▒▒▒◉ │ ",
            " │▒▒╲╱╲╱▒▒│ ",
            " ╰╮▒▒▒▒▒▒╭╯ ",
            "╱▒▒▒▒▒▒▒▒▒▒╲",
            "│▒▒▒▒▒▒▒▒▒▒│",
            "╰╮▒▒▒▒▒▒▒▒╭╯",
            " ╵╵╵╵  ╵╵╵╵ ",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::LampSnuff,
            EnemyMove::LampSlick,
            EnemyMove::LampFlare,
            EnemyMove::LampBlaze,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::LampSnuff => "Snuff",
            EnemyMove::LampSlick => "Oil Slick",
            EnemyMove::LampFlare => "Flare",
            EnemyMove::LampBlaze => "Blaze",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::LampSnuff => vec![
                Attack { damage: 8, hits: 1 },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::LampSlick => vec![
                Block(8),
                Debuff {
                    status: Status::Frail,
                    amount: 1,
                },
            ],
            EnemyMove::LampFlare => vec![Attack { damage: 6, hits: 3 }],
            EnemyMove::LampBlaze => vec![
                Attack {
                    damage: 16,
                    hits: 1,
                },
                AddCard {
                    card: CardId::Burn,
                    count: 2,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::LampSnuff
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        if ctx.turns % 4 == 3 {
            return LampBlaze;
        }
        match ctx.phase() {
            1 => {
                if prev == LampSnuff {
                    LampSlick
                } else {
                    LampSnuff
                }
            }
            2 => {
                if prev == LampFlare {
                    LampSnuff
                } else {
                    LampFlare
                }
            }
            _ => {
                if prev == LampFlare && rng.chance(40) {
                    LampSnuff
                } else {
                    LampFlare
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
