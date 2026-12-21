use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, MoveDef, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct CairnKing;

pub const GUARD: EnemyMove = EnemyMove::new(EnemyKind::CairnKing, 0);
pub const DECREE: EnemyMove = EnemyMove::new(EnemyKind::CairnKing, 1);
pub const LANDSLIDE: EnemyMove = EnemyMove::new(EnemyKind::CairnKing, 2);
pub const ENTOMB: EnemyMove = EnemyMove::new(EnemyKind::CairnKing, 3);

impl EnemySpec for CairnKing {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CairnKing
    }
    fn name(&self) -> &'static str {
        "The Cairn King"
    }
    fn blurb(&self) -> &'static str {
        "Boss: crowns himself in stone, decrees, buries you in landslides, and entombs you every fourth turn."
    }
    fn hp_range(&self) -> (i32, i32) {
        (205, 215)
    }
    /// The icon shown on the map for the whole act, so you know who waits at the end.
    fn icon(&self) -> Option<Icon> {
        // A crenellated crown around a star.
        Some(("▙▄▙\u{f005}▟▄▟", "BBBGBBB"))
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "     ╷  ╷  ╷  ╷",
            "   ╔═╧══╧══╧══╧═╗",
            "   ║▓▓▓▒▓▓▓▓▒▓▓▓║    ╔═══╗",
            "   ║▓▓◉▒▓◉▓▓▒▓▓▓║    ║▓▓▓║",
            "   ║▓▓▓▒▓▓▓▓▒▓▓▓║    ║▒▓▒║",
            "   ║▓▄▀▄▀▄▀▓▒▓▓▓║    ╚═══╝",
            "╔══╩═══╦═════╦══╩═══╗",
            "║▒▒▓▒▒▓║▒▒▓▒▓║▒▓▒▒▓▒║",
            "║▓▒▒▒▓▒║▒▒⌬▒▒║▒▒▒▓▒▓║",
            "║▒▓▒▒▓▒║▓▒▒▒▓║▓▒▒▓▒▒║",
            "╠═══╦══╩══╦══╩══╦═══╣",
            "║▒▓▒║▓▓▒▒▓║▒▓▒▓▒║▓▓▒║",
            "║▓▒▒║▒▒▓▒▓║▒▓▓▒▒║▒▒▓║",
            "║▒▓▒║▒▒▓▓▒║▓▒▒▓▒║▒▒▓║",
            "╠═══╩══╦══╩══╦══╩═══╣",
            "║▒▓▒▒▓▒║▓▒▒▒▓║▓▒▒▓▒▒║",
            "║▒▒▓▒▒▒║▒▓▒▒▓║▒▓▒▒▒▓║",
            "╚══════╩═════╩══════╝",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Crown Guard", |s| {
                s.block(20).apply_self(Status::Thorns, 1);
            }),
            MoveDef::new("Decree", |s| {
                s.damage(14, 1).apply(Status::Weak, 1);
            }),
            MoveDef::new("Landslide", |s| {
                s.damage(8, 3);
            }),
            MoveDef::new("Entomb", |s| {
                s.damage(22, 1).add_to_discard(CardId::Gnaw, 2);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        GUARD
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if ctx.turns % 4 == 3 {
            return ENTOMB;
        }
        match ctx.phase() {
            1 => {
                if prev == GUARD {
                    DECREE
                } else {
                    GUARD
                }
            }
            2 => {
                if prev == DECREE {
                    LANDSLIDE
                } else {
                    DECREE
                }
            }
            _ => {
                if prev == LANDSLIDE && rng.chance(40) {
                    DECREE
                } else {
                    LANDSLIDE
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
