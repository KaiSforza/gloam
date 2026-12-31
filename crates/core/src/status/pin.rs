use super::{Status, StatusSpec, Tone};

pub struct Pin;

impl StatusSpec for Pin {
    fn status(&self) -> Status {
        Status::Pin
    }
    fn name(&self) -> &'static str {
        "Pin"
    }
    fn explain(&self) -> &'static str {
        "At the end of your turn, choose cards in your hand to keep, up to this many."
    }
    fn describe(&self, n: i32) -> String {
        if n == 1 {
            "At the end of your turn, keep 1 card of your hand.".to_string()
        } else {
            format!("At the end of your turn, keep up to {n} cards of your hand.")
        }
    }
    fn tone(&self) -> Tone {
        Tone::Power
    }
    fn is_power(&self) -> bool {
        true
    }
}
