//! The notice shown when the terminal is smaller than the game needs.

pub const HEADING: &str = "Terminal too small";

/// What size is needed and what the terminal has.
pub fn needed(min_w: u16, min_h: u16, w: u16, h: u16) -> String {
    format!("Need {min_w}x{min_h}, have {w}x{h}.")
}

/// What to do about it (`can_quit` is false in a browser, where there is no `q`).
pub fn advice(can_quit: bool) -> &'static str {
    if can_quit {
        "Resize the window, or press q to quit."
    } else {
        "Resize the window."
    }
}
