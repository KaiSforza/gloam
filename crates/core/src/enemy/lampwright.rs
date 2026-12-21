use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveDef, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct Lampwright;

pub const SNUFF: EnemyMove = EnemyMove::new(EnemyKind::Lampwright, 0);
pub const SLICK: EnemyMove = EnemyMove::new(EnemyKind::Lampwright, 1);
pub const FLARE: EnemyMove = EnemyMove::new(EnemyKind::Lampwright, 2);
pub const BLAZE: EnemyMove = EnemyMove::new(EnemyKind::Lampwright, 3);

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
        // A lamp with pointed shoulders.
        Some(("▗▟▌\u{f0eb}▐▙▖", "BBBGBBB"))
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "          ╷",
            "          │",
            "       ╭──┴──╮    ╭─╮",
            "       │░╲░▒▒│    │◌│",
            "       │◉▒•░▒│    ╰─╯",
            "       │▼▲▼▒▒│",
            "       ╰─┬─┬─╯",
            "         │ │",
            "    ╭────┴─┴───╮",
            "    │░▒▒░░▒░▒▒░▒╲",
            "    │▒░▒▒░▒░░▒▒░▒╲",
            "    │▒░░╌╌◇╌╌▒▒░░▒╲",
            "╭─╮ │░▒░▒▒░░▒░▒▒░▒░╲",
            "│◌│ │░░▒░▒▒░▒░░▒▒░▒░╲",
            "╰─╯ │▒░▒░░▒▒░▒░▒▒░░▒░╲",
            "    │▒▒░▒░▒▒░░▒░▒▒░▒░░╲",
            "    ╰─┬──┬──┬───┬─────╯",
            "      ╵  ╵  ╵   ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Snuff", |s| {
                s.damage(8, 1).apply(Status::Weak, 1);
            }),
            MoveDef::new("Oil Slick", |s| {
                s.block(8).apply(Status::Frail, 1);
            }),
            MoveDef::new("Flare", |s| {
                s.damage(6, 3);
            }),
            MoveDef::new("Blaze", |s| {
                s.damage(16, 1).add_to_discard(CardId::Burn, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        SNUFF
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if ctx.turns % 4 == 3 {
            return BLAZE;
        }
        match ctx.phase() {
            1 => {
                if prev == SNUFF {
                    SLICK
                } else {
                    SNUFF
                }
            }
            2 => {
                if prev == FLARE {
                    SNUFF
                } else {
                    FLARE
                }
            }
            _ => {
                if prev == FLARE && rng.chance(40) {
                    SNUFF
                } else {
                    FLARE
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
