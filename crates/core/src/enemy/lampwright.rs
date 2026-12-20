use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::effect::Script;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct Lampwright;

impl EnemySpec for Lampwright {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Lampwright
    }
    fn name(&self) -> &'static str {
        "The Lampwright"
    }
    fn blurb(&self) -> &'static str {
        "Boss: snuffs your strength, slicks the floor, flares, and every fourth turn blazes."
    }
    fn hp_range(&self) -> (i32, i32) {
        (104, 112)
    }
    /// The icon shown on the map for the whole act, so you know who waits at the end.
    fn icon(&self) -> Option<Icon> {
        // A lamp with pointed shoulders.
        Some(("▗▟▌\u{f0eb}▐▙▖", "BBBGBBB"))
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "     ╭╮",
            "    ╭┴┴╮",
            "  ╭─┴──┴─╮",
            "  │╲◉  ◉╱│",
            " ╭┴──────┴╮",
            "╭┤▒╭────╮▒├╮",
            "││▒│ ✦  │▒││",
            "╰┤▒╰────╯▒├╯",
            " ╰╴      ╶╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::LampSnuff,
            EnemyMove::LampSlick,
            EnemyMove::LampFlare,
            EnemyMove::LampBlaze,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::LampSnuff => "Snuff",
            EnemyMove::LampSlick => "Oil Slick",
            EnemyMove::LampFlare => "Flare",
            EnemyMove::LampBlaze => "Blaze",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::LampSnuff => {
                s.damage(8, 1).apply(Status::Weak, 1);
            }
            EnemyMove::LampSlick => {
                s.block(8).apply(Status::Frail, 1);
            }
            EnemyMove::LampFlare => {
                s.damage(6, 3);
            }
            EnemyMove::LampBlaze => {
                s.damage(16, 1).add_to_discard(CardId::Burn, 2);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::LampSnuff
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        if ctx.turns % 4 == 3 {
            return LampBlaze;
        }
        match ctx.phase() {
            1 => {
                if prev == LampSnuff {
                    LampSlick
                } else {
                    LampSnuff
                }
            }
            2 => {
                if prev == LampFlare {
                    LampSnuff
                } else {
                    LampFlare
                }
            }
            _ => {
                if prev == LampFlare && rng.chance(40) {
                    LampSnuff
                } else {
                    LampFlare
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
