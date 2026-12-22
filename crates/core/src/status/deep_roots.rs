use super::{Status, StatusSpec, Tone};

pub struct DeepRoots;

impl StatusSpec for DeepRoots {
    fn status(&self) -> Status {
        Status::DeepRoots
    }
    fn name(&self) -> &'static str {
        "Deep Roots"
    }
    fn explain(&self) -> &'static str {
        "If Mush would die, he survives at 3 HP instead. Each stack saves him once."
    }
    fn glyph(&self) -> char {
        '\u{f1bb}'
    }
    fn tone(&self) -> Tone {
        Tone::Power
    }
    fn describe(&self, n: i32) -> String {
        format!("Mush survives a killing hit at 3 HP. Uses left: {n}.")
    }
    fn power_text(&self, n: i32) -> String {
        let times = match n {
            1 => "Once".to_string(),
            2 => "Twice".to_string(),
            n => format!("{n} times"),
        };
        format!("If Mush would die, he survives at 3 HP. {times}.")
    }
    fn is_power(&self) -> bool {
        true
    }
}
