use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveAction, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct AshenTempest;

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
        // The storm's eye: wind around a bolt.
        Some([
            ("·▄░", "MBB"),
            ("░\u{f0e7}·", "BGM"), // bolt
            (" ·▘", " MG"),
        ])
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ◦    ◦    ◦    ◦   ",
            "╭────────────────────╮",
            "╱░░░░░░░░░░░░░░░░░░░░╲",
            "│░░░ ◉░░░░░░░░░░◉ ░░░│",
            "│░░░░░░╲╱╲╱╲╱╲╱░░░░░░│",
            "╲▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒╱",
            " ╲╲ ▼▼  ▼▼  ▼▼  ▼▼ ╱╱ ",
            "   ╵    ╵    ╵    ╵   ",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::TempestGust,
            EnemyMove::TempestHail,
            EnemyMove::TempestSurge,
            EnemyMove::TempestEye,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::TempestGust => "Gust",
            EnemyMove::TempestHail => "Hail",
            EnemyMove::TempestSurge => "Surge",
            EnemyMove::TempestEye => "Eye of the Storm",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::TempestGust => vec![Attack { damage: 7, hits: 3 }],
            EnemyMove::TempestHail => vec![
                Attack { damage: 5, hits: 4 },
                Debuff {
                    status: Status::Frail,
                    amount: 1,
                },
            ],
            EnemyMove::TempestSurge => vec![
                Block(18),
                Buff {
                    status: Status::Strength,
                    amount: 2,
                },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::TempestEye => vec![
                Attack {
                    damage: 32,
                    hits: 1,
                },
                AddCard {
                    card: CardId::Burn,
                    count: 2,
                },
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::TempestGust
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        if ctx.turns % 4 == 3 {
            return TempestEye;
        }
        match ctx.phase() {
            1 => {
                if prev == TempestGust {
                    TempestSurge
                } else {
                    TempestGust
                }
            }
            2 => {
                if prev == TempestGust {
                    TempestHail
                } else {
                    TempestGust
                }
            }
            _ => {
                if prev == TempestHail && rng.chance(40) {
                    TempestGust
                } else {
                    TempestHail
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
