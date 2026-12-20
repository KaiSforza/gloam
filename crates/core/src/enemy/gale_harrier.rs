use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct GaleHarrier;

impl EnemySpec for GaleHarrier {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GaleHarrier
    }
    fn name(&self) -> &'static str {
        "Gale Harrier"
    }
    fn blurb(&self) -> &'static str {
        "Screeches you Frail and Vulnerable, then dives three times."
    }
    fn hp_range(&self) -> (i32, i32) {
        (38, 44)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "╲╌╲╲    ╱╱╌╱",
            " ╲▓▓╲╭──╮╱▓╱",
            "  ╲▓▓│◉◉│▓╱",
            "   ╲─╰▼▼╯╱  ·",
            "     ╲╱  ╌─╴",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::HarrierScreech, EnemyMove::HarrierDive]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::HarrierScreech => "Screech",
            EnemyMove::HarrierDive => "Dive",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::HarrierScreech => {
                s.apply(Status::Frail, 2).apply(Status::Vulnerable, 1);
            }
            EnemyMove::HarrierDive => {
                s.damage(6, 3);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::HarrierScreech
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            HarrierScreech => HarrierDive,
            _ => {
                if rng.chance(30) {
                    HarrierScreech
                } else {
                    HarrierDive
                }
            }
        }
    }
}
