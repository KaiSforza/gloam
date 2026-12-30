//! Terminal front end for Gloam. All game rules live in `gloam-core`; this
//! crate only turns input into engine actions and engine state into pixels.

/// The terminal library's input types, for a driver that presses keys on an [`app::App`]
/// (the text harness's key-driven backend) without a dependency of its own on them.
#[cfg(feature = "native")]
pub use ratatui::crossterm;

pub mod anim;
pub mod app;
pub mod art;
pub mod icons;
pub mod input;
pub mod theme;
pub mod upgrade;
pub mod view;
pub mod widgets;

/// The game's version and the commit it was built from, e.g. "v0.3.0 5c9e506".
pub fn version_label() -> String {
    format!("v{} {}", env!("CARGO_PKG_VERSION"), env!("GLOAM_REV"))
}

/// The smallest terminal the layout is designed for.
pub const MIN_WIDTH: u16 = 150;
pub const MIN_HEIGHT: u16 = 40;
