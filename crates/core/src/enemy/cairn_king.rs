use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::effect::Script;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct CairnKing;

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
            "    ▲  ▲  ▲  ▲",
            "   ╔╧══╧══╧══╧╗",
            "  ╱▓▓▓╲──╮╭──╱▓▓╲",
            "  │▓▓▓◉▓▓╲╱▓▓◉▓▓│",
            " ╔╧═══╤══╤══╤═══╧╗",
            " ║▓▓▓▓│▒▒│▒▒│▓▓▓▓║",
            "╔╧══╤═╧══╧══╧═╤══╧╗",
            "║▓▓▓│▒▒▒▒▒▒▒▒▒│▓▓▓║",
            "╚═══╧═══╛╘════╧═══╝",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::KingGuard,
            EnemyMove::KingDecree,
            EnemyMove::KingLandslide,
            EnemyMove::KingEntomb,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::KingGuard => "Crown Guard",
            EnemyMove::KingDecree => "Decree",
            EnemyMove::KingLandslide => "Landslide",
            EnemyMove::KingEntomb => "Entomb",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::KingGuard => {
                s.block(20).apply_self(Status::Thorns, 1);
            }
            EnemyMove::KingDecree => {
                s.damage(14, 1).apply(Status::Weak, 1);
            }
            EnemyMove::KingLandslide => {
                s.damage(8, 3);
            }
            EnemyMove::KingEntomb => {
                s.damage(26, 1).add_to_discard(CardId::Gnaw, 2);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::KingGuard
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        if ctx.turns % 4 == 3 {
            return KingEntomb;
        }
        match ctx.phase() {
            1 => {
                if prev == KingGuard {
                    KingDecree
                } else {
                    KingGuard
                }
            }
            2 => {
                if prev == KingDecree {
                    KingLandslide
                } else {
                    KingDecree
                }
            }
            _ => {
                if prev == KingLandslide && rng.chance(40) {
                    KingDecree
                } else {
                    KingLandslide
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
