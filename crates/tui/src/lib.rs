//! Terminal front end for Gloam. All game rules live in `gloam-core`; this
//! crate only turns input into engine actions and engine state into pixels.

pub mod anim;
pub mod app;
pub mod combat_ui;
pub mod icons;
pub mod play;
pub mod store;
pub mod theme;
pub mod view;
pub mod widgets;

// Moved to `gloam-middle`; the old paths keep working.
pub use gloam_middle::cards as cardview;
pub use gloam_middle::history as historyview;
pub use gloam_middle::library as libview;

/// The game's version and the commit it was built from, e.g. "v0.3.0 5c9e506".
pub fn version_label() -> String {
    format!("v{} {}", env!("CARGO_PKG_VERSION"), env!("GLOAM_REV"))
}

/// The smallest terminal the layout is designed for.
pub const MIN_WIDTH: u16 = 150;
pub const MIN_HEIGHT: u16 = 40;
