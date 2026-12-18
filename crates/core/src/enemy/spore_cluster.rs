use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::combat::Combat;
use crate::seed::Rng;
use crate::status::Status;

pub struct SporeCluster;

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
            "     ◦   ◦",
            "   ╭──╮╭──╮ ◦",
            "  ╭╯◉ ╰╯ ◉╰─╮",
            "  │  ░░░░░  │",
            "  ╰╮  ░░░  ╭╯",
            "   ╰───────╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::SporePuff, EnemyMove::SporeBurst]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::SporePuff => "Puff",
            EnemyMove::SporeBurst => "Burst",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::SporePuff => vec![Debuff {
                status: Status::Weak,
                amount: 1,
            }],
            EnemyMove::SporeBurst => vec![Attack { damage: 5, hits: 1 }],
            _ => vec![],
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(50) {
            SporePuff
        } else {
            SporeBurst
        }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == SporePuff || rng.chance(50) {
            SporeBurst
        } else {
            SporePuff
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
