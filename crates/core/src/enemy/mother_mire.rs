use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, Icon, phase_for};
use crate::combat::Combat;
use crate::effect::{Custom, CustomIntent, Script};
use crate::event::{Combatant, Event};
use crate::seed::Rng;
use crate::status::Status;

pub struct MotherMire;

/// Mother Mire's own effect: bring a Mire Leech into an empty slot, if there is one.
const SUMMON_LEECH: Custom = Custom {
    name: "mother_mire_summon",
    text: |_| "Summon a Mire Leech into an empty slot".to_string(),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Summon,
    run: |c, _, _, _| {
        if let Some(slot) = c.free_slot() {
            c.pending_spawns.push((slot, EnemyKind::MireLeech, true));
        }
    },
};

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
        // A bog-bloom, dripping at the edges.
        Some(("░▒▓\u{f06c}▓▒░", "MMBGBMM"))
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "   ╲╷╱  ╲╷╱  ╲╷╱",
            "    │ ╭──┴──╮ │",
            "  ╭─┴─╯░░▒▒░╰─┴─╮",
            " ╱▒▒◉░░░◉░░░◉▒▒▒╲",
            "│▒▒╭─╯░▒▒▒░╰─╮▒▒▒│",
            "╰╮░╵ ╭╮░▒░╭╮ ╵░╭╯",
            " ╰╮ ╭╯╰───╯╰╮ ╭╯",
            "  ╰─╯       ╰─╯",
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
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::MireLash => {
                s.damage(7, 1);
            }
            EnemyMove::MireSummon => {
                s.block(6).custom(&SUMMON_LEECH, 0);
            }
            EnemyMove::MireFrenzy => {
                s.damage(5, 3);
            }
            EnemyMove::MireCrush => {
                s.damage(20, 1).apply(Status::Strength, -1);
            }
            _ => {}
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
