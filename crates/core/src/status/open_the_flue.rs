use super::{Status, StatusSpec, Tone};
use crate::combat::Combat;
use crate::event::Event;

pub struct OpenTheFlue;

impl StatusSpec for OpenTheFlue {
    fn status(&self) -> Status {
        Status::OpenTheFlue
    }
    fn name(&self) -> &'static str {
        "Open Flue"
    }
    fn explain(&self) -> &'static str {
        "At the start of your turn, random cards in your hand cost less."
    }
    fn describe(&self, n: i32) -> String {
        if n == 1 {
            "Turn start: a random card in your hand costs 1 less.".to_string()
        } else {
            format!("Turn start: {n} random cards in your hand cost 1 less.")
        }
    }
    fn glyph(&self) -> char {
        '\u{f0e4}'
    }
    fn tone(&self) -> Tone {
        Tone::Good
    }
    fn is_power(&self) -> bool {
        true
    }
    fn on_hand_drawn(&self, c: &mut Combat, stacks: i32) {
        c.events.push(Event::PowerTriggered {
            status: Status::OpenTheFlue,
        });
        for _ in 0..stacks {
            c.cut_random_in_hand(1);
        }
    }
}
