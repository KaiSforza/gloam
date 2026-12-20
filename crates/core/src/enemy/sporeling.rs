use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::Script;
use crate::seed::Rng;

pub struct Sporeling;

impl EnemySpec for Sporeling {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Sporeling
    }
    fn name(&self) -> &'static str {
        "Sporeling"
    }
    fn blurb(&self) -> &'static str {
        "A scrap of spore. Nibbles."
    }
    fn hp_range(&self) -> (i32, i32) {
        (4, 6)
    }
    fn art(&self) -> &'static [&'static str] {
        &["", "", "     ╭──╮", "    ╱◉  ◉╲", "    ╰╮░░╭╯", "     ╰╯╰╯"]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::SporelingNibble]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::SporelingNibble => "Nibble",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        if mv == EnemyMove::SporelingNibble {
            s.damage(3, 1);
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        SporelingNibble
    }
    fn next_move(&self, _prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        SporelingNibble
    }
}
