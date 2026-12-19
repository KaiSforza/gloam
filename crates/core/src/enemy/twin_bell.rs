use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct TwinBell;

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
            "          ╭╮",
            "         ╭╯╰╮",
            "        ╱    ╲",
            "       ╱ ◉  ◉ ╲",
            "      │  ▄▄▄▄  │",
            "     ╱▀▀▀▀▀▀▀▀▀▀╲",
            "     ╰────┬┬────╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::BellToll, EnemyMove::BellClang]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::BellToll => "Toll",
            EnemyMove::BellClang => "Clang",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::BellToll => vec![Attack { damage: 6, hits: 1 }],
            EnemyMove::BellClang => vec![
                Block(8),
                Debuff {
                    status: Status::Frail,
                    amount: 1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(50) { BellToll } else { BellClang }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == BellClang || rng.chance(55) {
            BellToll
        } else {
            BellClang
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
