use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct TwinBell;

pub const TOLL: EnemyMove = EnemyMove::new(EnemyKind::TwinBell, 0);
pub const CLANG: EnemyMove = EnemyMove::new(EnemyKind::TwinBell, 1);

impl EnemySpec for TwinBell {
    fn kind(&self) -> EnemyKind {
        EnemyKind::TwinBell
    }
    fn name(&self) -> &'static str {
        "Twin Bell"
    }
    fn blurb(&self) -> &'static str {
        "Always found in pairs. When one falls, the other enrages."
    }
    fn hp_range(&self) -> (i32, i32) {
        (34, 38)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "         ╷",
            "         │",
            "       ╭─┴─╮",
            "       ╱░▒░╲",
            "      ╱░▒░░▒╲",
            "     ╱▒░▒░▒▒░╲",
            "    ╱▒╲░▒░╱▒░▒╲",
            "   ╱▒▒░◉░◉▒▒░▒░╲",
            "  ╱░▒▒░▒░▒▒░░⌬░▒╲",
            "  │░▼▲▼▲▼▲▼▒░▒░░▒╲",
            "  │▒╌╌╌╌╌░░▒▒░▒░▒│",
            " ╭╯▒░░▒▒░▒░▒▒░░▒░╰╮",
            " ╰───────┬────────╯",
            "         │",
            "        ╶╯",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Toll", |s| {
                s.damage(6, 1);
            }),
            MoveDef::new("Clang", |s| {
                s.block(8).apply(Status::Frail, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(50) { TOLL } else { CLANG }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == CLANG || rng.chance(55) {
            TOLL
        } else {
            CLANG
        }
    }
    fn on_death(&self, c: &mut Combat, _dead: usize) {
        // Its twin flies into a rage.
        for j in c.living_enemies() {
            if c.enemies[j].kind == EnemyKind::TwinBell {
                c.events.push(Event::Enraged { enemy: j });
                c.apply_status(Combatant::Enemy(j), Status::Strength, 2);
            }
        }
    }
}
