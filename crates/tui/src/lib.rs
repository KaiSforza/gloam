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

/// The smallest terminal the layout is designed for.
pub const MIN_WIDTH: u16 = 150;
pub const MIN_HEIGHT: u16 = 40;
