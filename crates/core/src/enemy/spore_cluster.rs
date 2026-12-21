use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::combat::Combat;
use crate::seed::Rng;
use crate::status::Status;

pub struct SporeCluster;

pub const PUFF: EnemyMove = EnemyMove::new(EnemyKind::SporeCluster, 0);
pub const BURST: EnemyMove = EnemyMove::new(EnemyKind::SporeCluster, 1);

impl EnemySpec for SporeCluster {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SporeCluster
    }
    fn name(&self) -> &'static str {
        "Spore Cluster"
    }
    fn blurb(&self) -> &'static str {
        "Leaves two Sporelings behind when it dies."
    }
    fn hp_range(&self) -> (i32, i32) {
        (9, 12)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "      ╭─╮    ◦",
            "     ╭╯◉╰╮      ◌",
            "   ╭─┴───┴──╮     ◦",
            "   │░╲░▒▒░╱░│  ·",
            "   │░▒◉░▒◉░▒├─────╮",
            "   │▒▼▲▼▲▼▲░│▒░◉◉▒│",
            "   │▒░░▒░▒▒░│▒▼▲▼▲│",
            "   ╰─┬────┬─┴─────╯",
            "     ╵    ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Puff", |s| {
                s.apply(Status::Weak, 1);
            }),
            MoveDef::new("Burst", |s| {
                s.damage(5, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(50) { PUFF } else { BURST }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == PUFF || rng.chance(50) {
            BURST
        } else {
            PUFF
        }
    }
    fn on_death(&self, c: &mut Combat, dead: usize) {
        // Two Sporelings: one where it stood, one in another free place (or a new one,
        // while the field has room).
        c.pending_spawns.push((dead, EnemyKind::Sporeling, false));
        if let Some(slot) = c.extra_slot() {
            c.pending_spawns.push((slot, EnemyKind::Sporeling, false));
        }
    }
}
