use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveDef, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct AshenTempest;

pub const GUST: EnemyMove = EnemyMove::new(EnemyKind::AshenTempest, 0);
pub const HAIL: EnemyMove = EnemyMove::new(EnemyKind::AshenTempest, 1);
pub const SURGE: EnemyMove = EnemyMove::new(EnemyKind::AshenTempest, 2);
pub const EYE: EnemyMove = EnemyMove::new(EnemyKind::AshenTempest, 3);

impl EnemySpec for AshenTempest {
    fn kind(&self) -> EnemyKind {
        EnemyKind::AshenTempest
    }
    fn name(&self) -> &'static str {
        "The Ashen Tempest"
    }
    fn blurb(&self) -> &'static str {
        "Boss: gusts, hails, surges stronger, and every fourth turn the eye passes over you."
    }
    fn hp_range(&self) -> (i32, i32) {
        (260, 270)
    }
    /// The icon shown on the map for the whole act, so you know who waits at the end.
    fn icon(&self) -> Option<Icon> {
        // Wind around the storm's bolt.
        Some(("░·≈\u{f0e7}≈·░", "MMBGBMM"))
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ┏━━┓  ┏━━━━┓  ┏━━━┓",
            "┏━━┛░░┗━━┛░░░░┗━━┛░░░┗━━┓",
            "┃▒▓╲╲╲░░▒▒░▒▒░▒░▓▒▒░▒▓░▒┃",
            "┃░░┏━━━━━┓░▓▒▒░▒▓░▒▒░░▒▒┃",
            "┃▒▒┃▓▓◉▓▓┃▒▓░▒▒░░▒▒░▒▒░▒┃",
            "┃▓▒┗━━━━━┛░░▒▒░▒▒░▒░▓▒▒░┃",
            "┃▓░▒▒▼▼▼▼▼▼▼▼▼▼▼▼▒░▒▓░▒▒┃",
            "┃░▒▒░▓▓▓▓▓▓▓▓▓▓▓▓▒▒░░▒▒░┃",
            "┗━━━━┓▒░▒░▓▒▒░▒▓░▒▒┏━━━━┛",
            "      ╲▓▒▓▓▒▓▓▒▓▓▒╱ ╲",
            "  ╱    ╲▓▓▒▓▓▒▓▓▒╱   ╲",
            "    ╱   ╲▒▓▓▒▓▓▒╱     ◆",
            " ╱       ╲▓▒▓▓▒╱     ╱",
            "   ╱      ╲▓▓▒╱     ◆",
            "     ╱     ╲▓╱       ╲",
            "  ╱         ▼         ◆",
            "     ░▒░░▒░░▒░▒░░▒   ✦",
            "   ░▒░░▒▒░░▒░▒▒░░▒░░▒░",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Gust", |s| {
                s.damage(7, 3);
            }),
            MoveDef::new("Hail", |s| {
                s.damage(5, 4).apply(Status::Frail, 1);
            }),
            MoveDef::new("Surge", |s| {
                s.block(18)
                    .apply_self(Status::Strength, 2)
                    .apply(Status::Weak, 1);
            }),
            MoveDef::new("Eye of the Storm", |s| {
                s.damage(32, 1).add_to_discard(CardId::Burn, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        GUST
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if ctx.turns % 4 == 3 {
            return EYE;
        }
        match ctx.phase() {
            1 => {
                if prev == GUST {
                    SURGE
                } else {
                    GUST
                }
            }
            2 => {
                if prev == GUST {
                    HAIL
                } else {
                    GUST
                }
            }
            _ => {
                if prev == HAIL && rng.chance(40) {
                    GUST
                } else {
                    HAIL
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
            c.apply_status(Combatant::Enemy(i), Status::Strength, 3);
        }
    }
}
