//! The sentences a screen of the front end shows around its drawing: headings, hints and
//! empty-state lines. One module per screen. Layout, colour and glyph-built key hints stay
//! in the front end.

pub mod map;

pub mod fight;
pub mod history;
pub mod library;
pub mod new_run;
pub mod overlay;
pub mod picker;
pub mod quick_pool;
pub mod relics;
pub mod shop;
pub mod title;
pub mod too_small;
pub mod upgrade;
