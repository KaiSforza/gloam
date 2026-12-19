use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveAction, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct SlagTitan;

impl EnemySpec for SlagTitan {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SlagTitan
    }
    fn name(&self) -> &'static str {
        "The Slag Titan"
    }
    fn blurb(&self) -> &'static str {
        "Boss: hammers with Molten Fist, forges armour, quakes the ground, and melts down every fourth turn."
    }
    fn hp_range(&self) -> (i32, i32) {
        (275, 285)
    }
    /// The icon shown on the map for the whole act, so you know who waits at the end.
    fn icon(&self) -> Option<Icon> {
        // An anvil.
        Some([
            ("▟▄▙", "BBB"),
            ("█\u{f0ad}█", "BGB"), // wrench
            (" ▀ ", " B "),
        ])
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╱╲  ▲▲▲▲  ╱╲  ",
            "  ╭──────────╮  ",
            " ╱▓▓▓▓▓▓▓▓▓▓▓▓╲ ",
            " │▓ ◉▒▒▒▒▒▒◉ ▓│ ",
            " │▓▓▓╲╱╲╱╲╱▓▓▓│ ",
            "╭┴────────────┴╮",
            "│▓▓▓▓▓▓▓▓▓▓▓▓▓▓│",
            "│▓▓▓▓▓▓▓▓▓▓▓▓▓▓│",
            "╰┬┬┬╯      ╰┬┬┬╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::TitanFist,
            EnemyMove::TitanForge,
            EnemyMove::TitanQuake,
            EnemyMove::TitanMeltdown,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::TitanFist => "Molten Fist",
            EnemyMove::TitanForge => "Forge Armor",
            EnemyMove::TitanQuake => "Quake",
            EnemyMove::TitanMeltdown => "Meltdown",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::TitanFist => vec![
                Attack {
                    damage: 18,
                    hits: 1,
                },
                AddCard {
                    card: CardId::Burn,
                    count: 1,
                },
            ],
            EnemyMove::TitanForge => vec![
                Block(22),
                Buff {
                    status: Status::Strength,
                    amount: 3,
                },
            ],
            EnemyMove::TitanQuake => vec![
                Attack { damage: 9, hits: 3 },
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
            ],
            EnemyMove::TitanMeltdown => vec![
                Attack {
                    damage: 36,
                    hits: 1,
                },
                AddCard {
                    card: CardId::Burn,
                    count: 3,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::TitanFist
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        if ctx.turns % 4 == 3 {
            return TitanMeltdown;
        }
        match ctx.phase() {
            1 => {
                if prev == TitanFist {
                    TitanForge
                } else {
                    TitanFist
                }
            }
            2 => {
                if prev == TitanQuake {
                    TitanFist
                } else {
                    TitanQuake
                }
            }
            _ => {
                if prev == TitanQuake && rng.chance(40) {
                    TitanFist
                } else {
                    TitanQuake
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
