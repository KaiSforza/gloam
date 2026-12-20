use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, phase_for};
use crate::card::CardId;
use crate::combat::Combat;
use crate::effect::Script;
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct Sexton;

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
            "      ╭─────╮     ╭─╮",
            "     ╱▓▓▓▓▓▓▓╲    │◯│",
            "    │▓▓◉───◉▓▓│   ╰┬╯",
            "    │▓▓▓▒▒▒▓▓▓│    │",
            " ╭──┴──┬───┬──┴────╯",
            "╱▒▒│▒▒▒│▒▒▒│▒▒▒│▒▒╲",
            "│▒▒│▒▒▒│▒▒▒│▒▒▒│▒▒│",
            "╰──╵───╵───╵───╵──╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::SextonTithe,
            EnemyMove::SextonKnell,
            EnemyMove::SextonDig,
            EnemyMove::SextonScythe,
            EnemyMove::SextonInterment,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::SextonTithe => "Tithe",
            EnemyMove::SextonKnell => "Knell",
            EnemyMove::SextonDig => "Dig",
            EnemyMove::SextonScythe => "Scythe",
            EnemyMove::SextonInterment => "Interment",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::SextonTithe => {
                s.damage(7, 1).add_to_discard(CardId::Gnaw, 1);
            }
            EnemyMove::SextonKnell => {
                s.block(14).apply(Status::Weak, 1);
            }
            EnemyMove::SextonDig => {
                s.block(14).apply_self(Status::Strength, 2);
            }
            EnemyMove::SextonScythe => {
                s.damage(4, 3);
            }
            EnemyMove::SextonInterment => {
                s.damage(24, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::SextonTithe
    }
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match ctx.turns % 4 {
            2 => return SextonDig,
            3 => return SextonInterment,
            _ => {}
        }
        match ctx.phase() {
            1 => {
                if prev == SextonTithe {
                    SextonKnell
                } else {
                    SextonTithe
                }
            }
            2 => {
                if prev == SextonScythe {
                    SextonTithe
                } else {
                    SextonScythe
                }
            }
            _ => {
                if prev == SextonScythe && rng.chance(40) {
                    SextonTithe
                } else {
                    SextonScythe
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
