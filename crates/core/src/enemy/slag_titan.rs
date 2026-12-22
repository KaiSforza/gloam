use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveDef, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::effect::{Custom, CustomIntent};
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct SlagTitan;

/// Forge Armor's own effect: Strength for the Titan's next move only (it never stacks).
pub const SURGE: Custom = Custom {
    name: "surge",
    text: |n| format!("Gain {n} Strength until its next move is over"),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Buff,
    run: |c, source, _, n| {
        if let Combatant::Enemy(i) = source {
            c.gain_surge(i, n);
        }
    },
};

pub const FIST: EnemyMove = EnemyMove::new(EnemyKind::SlagTitan, 0);
pub const FORGE: EnemyMove = EnemyMove::new(EnemyKind::SlagTitan, 1);
pub const QUAKE: EnemyMove = EnemyMove::new(EnemyKind::SlagTitan, 2);
pub const MELTDOWN: EnemyMove = EnemyMove::new(EnemyKind::SlagTitan, 3);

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
        // An anvil with a hammer.
        Some(("▟█▙\u{f0ad}▟█▙", "BBBGBBB"))
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "        ⠒    ⠔        ┏━━━┓",
            "          ⠢    ⠒      ┃▓█▓┃",
            "      ┏━━━━━━━━┓      ┃█▓█┃",
            "      ┃▓╲▓╲▓█▓▓┃      ┗━━━┛",
            "      ┃█◉▓◉▓█▓▓┃        ╱▓╱",
            "      ┃▼▲▼▲▼▲▼▲┃       ╱▓╱",
            "      ┗━━┳━━┳━━┛      ╱▓╱",
            "         ┃  ┃        ╱▓╱",
            "  ┏━━━━━━┻━━┻━━━━━━━┓▓╱",
            "  ┃▓▒▓▓█▓▒▓▓▒▓█▓▒▓▓▒┃  ✦",
            "  ┃▓▒▓▓┏━━┳━┳━━┓▓╲▓▓┃",
            "  ┃▓╱▓▒┃▲▲┃▲┃▲▲┃▓█╱▒┃",
            "  ┃▓▒╲▓┃▲▲┃▲┃▲▲┃▓▒▓▓┃",
            "  ┃▓▒▓▓┗━━┻━┻━━┛▓▒▓▓┃",
            "  ┃▓█▓▒▓╲▒▓▓█▓▒╱▓▒▓█┃",
            "  ┗━┳━━━━┳━━━┳━━━━┳━┛",
            "    ┃▓✦█▓┃ ✦ ┃▓▒█▓┃",
            "    ┗━━━━┛   ┗━━━━┛",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Molten Fist", |s| {
                s.damage(18, 1).add_to_discard(CardId::Burn, 1);
            }),
            MoveDef::new("Forge Armor", |s| {
                s.block(22).custom(&SURGE, 3);
            }),
            MoveDef::new("Quake", |s| {
                s.damage(9, 3).apply(Status::Vulnerable, 1);
            }),
            MoveDef::new("Meltdown", |s| {
                s.damage(29, 1).add_to_discard(CardId::Burn, 3);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        FIST
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if ctx.turns % 4 == 3 {
            return MELTDOWN;
        }
        match ctx.phase() {
            1 => {
                if prev == FIST {
                    FORGE
                } else {
                    FIST
                }
            }
            2 => {
                if prev == QUAKE {
                    FIST
                } else {
                    QUAKE
                }
            }
            _ => {
                if prev == QUAKE && rng.chance(40) {
                    FIST
                } else {
                    QUAKE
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
