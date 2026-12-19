//! Terminal front end for Gloam. All game rules live in `gloam-core`; this
//! crate only turns input into engine actions and engine state into pixels.

pub mod anim;
pub mod app;
pub mod cardview;
pub mod combat_ui;
pub mod historyview;
pub mod icons;
pub mod libview;
pub mod play;
pub mod store;
pub mod theme;
pub mod view;
pub mod widgets;

/// The game's version and the commit it was built from, e.g. "v0.2.0 5c9e506".
pub fn version_label() -> String {
    format!("v{} {}", env!("CARGO_PKG_VERSION"), env!("GLOAM_REV"))
}

/// The smallest terminal the layout is designed for.
pub const MIN_WIDTH: u16 = 150;
pub const MIN_HEIGHT: u16 = 40;
