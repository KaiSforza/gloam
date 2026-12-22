use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveDef, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct Sexton;

pub const TITHE: EnemyMove = EnemyMove::new(EnemyKind::Sexton, 0);
pub const KNELL: EnemyMove = EnemyMove::new(EnemyKind::Sexton, 1);
pub const DIG: EnemyMove = EnemyMove::new(EnemyKind::Sexton, 2);
pub const SCYTHE: EnemyMove = EnemyMove::new(EnemyKind::Sexton, 3);
pub const INTERMENT: EnemyMove = EnemyMove::new(EnemyKind::Sexton, 4);

impl EnemySpec for Sexton {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Sexton
    }
    fn name(&self) -> &'static str {
        "The Sexton"
    }
    fn blurb(&self) -> &'static str {
        "Boss: collects the tithe, tolls the knell, and every fourth turn lays you in the ground."
    }
    fn hp_range(&self) -> (i32, i32) {
        (190, 200)
    }
    /// The icon shown on the map for the whole act, so you know who waits at the end.
    fn icon(&self) -> Option<Icon> {
        // A tolling bell between mourners.
        Some(("·▄▐\u{f0f3}▌▄·", "MBBGBBM"))
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "              ╔══════╗",
            "              ╵      ║",
            "     ╔══════╗        ║",
            "     ║▓▒▓▓▓▒║        ║",
            "     ║▒▓▓▓▒▓║        ║",
            "     ║▓◉▒◉▓▓║        ║",
            "     ║▓▒▓▓▓▒║        ║",
            "     ║▒▄▀▄▀▄║        ║",
            "     ║▓▓▒▓▓▓║        ║",
            "   ╔═╩══════╩═════╗  ║",
            "   ║░░▒░▒╷▒░▒░░▒░▒║  ║",
            "   ║░▒░▒╔╧╗░▒▒░░▒▒╠══╣",
            "   ║░▒░▒╱▒╲▒▒░░▒░▒║  ║",
            "   ║░░▒▒╚═╝░▒░◇░▒░║  ║",
            "   ║░▒░▒░▒░▒░░▒░▒▒║  ║",
            "   ║▒░▒░░▒░▒▒░░▒▒░║  ║",
            "   ╚═╦══╦═══╦══╦══╝  ║",
            "     ╵  ╵   ╵  ╵     ╵",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Tithe", |s| {
                s.damage(7, 1).add_to_discard(CardId::Gnaw, 1);
            }),
            MoveDef::new("Knell", |s| {
                s.block(14).apply(Status::Weak, 1);
            }),
            MoveDef::new("Dig", |s| {
                s.block(14).apply_self(Status::Strength, 2);
            }),
            MoveDef::new("Scythe", |s| {
                s.damage(4, 3);
            }),
            MoveDef::new("Interment", |s| {
                s.damage(24, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        TITHE
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        match ctx.turns % 4 {
            // Dig comes in three of every four cycles: the second cycle of each sixteen
            // turns has none, so he gains 25% less Strength from it.
            2 if (ctx.turns / 4) % 4 != 1 => return DIG,
            3 => return INTERMENT,
            _ => {}
        }
        match ctx.phase() {
            1 => {
                if prev == TITHE {
                    KNELL
                } else {
                    TITHE
                }
            }
            2 => {
                if prev == SCYTHE {
                    TITHE
                } else {
                    SCYTHE
                }
            }
            _ => {
                if prev == SCYTHE && rng.chance(40) {
                    TITHE
                } else {
                    SCYTHE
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
