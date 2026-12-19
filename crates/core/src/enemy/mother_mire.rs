use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveAction, phase_for};
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct MotherMire;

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
        // A dripping bog-bloom.
        Some([
            ("░▄▒", "MBM"),
            ("▒\u{f06c}░", "BGB"), // leaf
            ("▝▒▘", "BBB"),
        ])
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "      ╱╲   ╱╲╱╲   ╱╲",
            "     ╭──────────────╮",
            "    ╱ ▒▒▒▒▒▒▒▒▒▒▒▒▒▒ ╲",
            "   │   ◉    ◉     ◉   │",
            "   │  ╲╱╲╱╲╱╲╱╲╱╲╱╲╱  │",
            "   │ ░░░░░░░░░░░░░░░░ │",
            "    ╲╲ ░░░░░░░░░░░░ ╱╱",
            "     ╰╯╰╯╰╯╰╯╰╯╰╯╰╯╰╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::MireLash,
            EnemyMove::MireSummon,
            EnemyMove::MireFrenzy,
            EnemyMove::MireCrush,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::MireLash => "Lash",
            EnemyMove::MireSummon => "Summon",
            EnemyMove::MireFrenzy => "Frenzy",
            EnemyMove::MireCrush => "Crush",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::MireLash => vec![Attack { damage: 7, hits: 1 }],
            EnemyMove::MireSummon => vec![Block(6), Summon(EnemyKind::MireLeech)],
            EnemyMove::MireFrenzy => vec![Attack { damage: 5, hits: 3 }],
            EnemyMove::MireCrush => vec![
                Attack {
                    damage: 20,
                    hits: 1,
                },
                Debuff {
                    status: Status::Strength,
                    amount: -1,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        MireLash
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        // The big blow lands on every fourth turn.
        if ctx.turns % 4 == 3 {
            return MireCrush;
        }
        match ctx.phase() {
            1 => {
                if prev != MireSummon && ctx.free_slots > 0 {
                    MireSummon
                } else {
                    MireLash
                }
            }
            2 => {
                if prev == MireLash {
                    MireFrenzy
                } else {
                    MireLash
                }
            }
            _ => {
                if prev == MireFrenzy && rng.chance(40) {
                    MireLash
                } else {
                    MireFrenzy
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
