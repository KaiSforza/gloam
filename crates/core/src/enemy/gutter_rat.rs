use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::effect::{Custom, CustomIntent, Script};
use crate::event::{Combatant, Event};
use crate::seed::Rng;

pub struct GutterRat;

/// The rat's own effect: take a card from your draw pile (or the discard pile if that is
/// empty). It goes back to you when the rat dies.
const STEAL: Custom = Custom {
    name: "gutter_rat_steal",
    text: |_| "Steal a card from your draw pile".to_string(),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Steal,
    run: |c, source, _, _| {
        // Your hand is already gone by now.
        let Combatant::Enemy(i) = source else { return };
        if c.enemies[i].stolen.is_some() {
            return;
        }
        let pile = if c.draw.is_empty() {
            &mut c.discard
        } else {
            &mut c.draw
        };
        if !pile.is_empty() {
            let k = c.rng_ai.below(pile.len() as u32) as usize;
            let card = pile.remove(k);
            c.enemies[i].stolen = Some(card);
            c.events.push(Event::CardStolen { enemy: i, card });
        }
    },
};

impl EnemySpec for GutterRat {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GutterRat
    }
    fn name(&self) -> &'static str {
        "Gutter Rat"
    }
    fn blurb(&self) -> &'static str {
        "Steals a card from your draw pile. Kill it to get the card back."
    }
    fn hp_range(&self) -> (i32, i32) {
        (6, 9)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╭╮  ╭╮",
            " ╭╯╰──╯╰╮",
            "╭╯▒◉▒▒◉▒╰──╮",
            "╰──╮▼▒▒▒▒╭╯╰━",
            "  ▭╰╮╭╮╭╮╱",
            "    ╰╯╰╯╰╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::RatNibble, EnemyMove::RatSteal]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::RatNibble => "Nibble",
            EnemyMove::RatSteal => "Steal",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::RatNibble => {
                s.damage(3, 1);
            }
            EnemyMove::RatSteal => {
                s.damage(1, 1).custom(&STEAL, 0);
            }
            _ => {}
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(60) { RatSteal } else { RatNibble }
    }
    fn next_move(&self, _prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if ctx.holding || !rng.chance(40) {
            RatNibble
        } else {
            RatSteal
        }
    }
}
