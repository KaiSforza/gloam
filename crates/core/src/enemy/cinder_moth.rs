use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::card::CardId;
use crate::seed::Rng;

pub struct CinderMoth;

pub const DUST: EnemyMove = EnemyMove::new(EnemyKind::CinderMoth, 0);
pub const SWOOP: EnemyMove = EnemyMove::new(EnemyKind::CinderMoth, 1);

impl EnemySpec for CinderMoth {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CinderMoth
    }
    fn name(&self) -> &'static str {
        "Cinder Moth"
    }
    fn blurb(&self) -> &'static str {
        "Dusts you with Burn cards that hurt while in your hand."
    }
    fn hp_range(&self) -> (i32, i32) {
        (14, 18)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ◦      ◦╭────────╮",
            "   ╲    ╱ │░▒░░▒▓░░│",
            "   ╭────┬─┤▓░░▒◦░▓░│",
            "   │╲  ╱│ ╰────────╯  ◦",
            "   │ ◉◉ │ ╭──────────╮",
            "   │▼▲▼▲├─┤▒░░▓░▒░░▒▓│",
            "   ╰┬──┬╯ │▒░░·▓░░▒░░│",
            "    ╵  ╵  │░░▒░░▓·▒░░│",
            "          ╰──────────╯ ·",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Dust", |s| {
                s.add_to_discard(CardId::Burn, 1);
            }),
            MoveDef::new("Swoop", |s| {
                s.damage(6, 1);
            }),
        ];
        MOVES
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        if rng.chance(60) { DUST } else { SWOOP }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        if prev == DUST || !rng.chance(60) {
            SWOOP
        } else {
            DUST
        }
    }
}
