use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveDef, phase_for};
use crate::combat::Combat;
use crate::effect::{Custom, CustomIntent};
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct MotherMire;

/// Mother Mire's own effect: bring a Mire Leech into an empty slot, if there is one.
const SUMMON_LEECH: Custom = Custom {
    name: "mother_mire_summon",
    text: |_| "Summon a Mire Leech into an empty slot".to_string(),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Summon,
    run: |c, _, _, _| {
        if let Some(slot) = c.free_slot() {
            c.pending_spawns.push((slot, EnemyKind::MireLeech, true));
        }
    },
};

pub const LASH: EnemyMove = EnemyMove::new(EnemyKind::MotherMire, 0);
pub const SUMMON: EnemyMove = EnemyMove::new(EnemyKind::MotherMire, 1);
pub const FRENZY: EnemyMove = EnemyMove::new(EnemyKind::MotherMire, 2);
pub const CRUSH: EnemyMove = EnemyMove::new(EnemyKind::MotherMire, 3);

impl EnemySpec for MotherMire {
    fn kind(&self) -> EnemyKind {
        EnemyKind::MotherMire
    }
    fn name(&self) -> &'static str {
        "Mother Mire"
    }
    fn blurb(&self) -> &'static str {
        "Raises Leeches, lashes out, and every fourth turn crushes you and drains your Strength."
    }
    fn hp_range(&self) -> (i32, i32) {
        (100, 108)
    }
    /// The icon shown on the map for the whole act, so you know who waits at the end.
    fn icon(&self) -> Option<Icon> {
        // A bog-bloom, dripping at the edges.
        Some(("░▒▓\u{f06c}▓▒░", "MMBGBMM"))
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╲╷╱    ╲╷╱    ╲╷╱",
            "   │      │      │",
            " ╭─┴──────┴──────┴──╮",
            "╭╯░▒░▒▒░▒░░▒▒░▒░▒▒░░╰╮",
            "│░▒╲░▒▒░▒╲▒▒░░▒░▒▒░▒░░╲",
            "│▒░◉░▒◉░░◉░▒▒░▒░░▒▒░▒░▒╲",
            "│▒░░▒░▒▒░▒░░▒▒░▒░▒▒░░▒░▒╲",
            "│▒▒▼▼▼▼▼▼▼▼▼▼▒░░▒░▒▒░▒░░│",
            "│░▒▓▓▓▓▓▓▓▓▓▓▒▒░▒░░▒▒░▒░│",
            "│░▒▲▲▲▲▲▲▲▲▲▲░▒▒░▒░▒▒░░▒│",
            "╰╮▒░▒▒◦▒░░▒▒░▒·▒▒░░▒░▒▒░│",
            " ╰╮▒░░▒▒░▒░▒▒░░▒░▒◦░▒░░╭╯",
            "  ╰╮░▒░▒▒░░◦░▒▒░▒░░▒▒░╭╯",
            "   ╰╮░░▒░▒▒░▒░░·▒░▒░▒╭╯",
            "    ╰╮▒░▒░░▒▒░▒░▒▒░░╭╯",
            "     ╰┬──┬──┬────┬──╯",
            "      │  │  │    │",
            "      ╵  ╵  ╵    ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Lash", |s| {
                s.damage(7, 1);
            }),
            MoveDef::new("Summon", |s| {
                s.block(6).custom(&SUMMON_LEECH, 0);
            }),
            MoveDef::new("Frenzy", |s| {
                s.damage(5, 3);
            }),
            MoveDef::new("Crush", |s| {
                s.damage(20, 1).apply(Status::Strength, -1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        LASH
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        // The big blow lands on every fourth turn.
        if ctx.turns % 4 == 3 {
            return CRUSH;
        }
        match ctx.phase() {
            1 => {
                if prev != SUMMON && ctx.free_slots > 0 {
                    SUMMON
                } else {
                    LASH
                }
            }
            2 => {
                if prev == LASH {
                    FRENZY
                } else {
                    LASH
                }
            }
            _ => {
                if prev == FRENZY && rng.chance(40) {
                    LASH
                } else {
                    FRENZY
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
