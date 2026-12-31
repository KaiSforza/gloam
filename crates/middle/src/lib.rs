//! The game's rules and state between the engine (`gloam-core`) and a screen: no
//! terminal, no database. No `ratatui`, `crossterm` or `rusqlite` here, ever. Things
//! move here step by step.

pub mod cards;
pub mod combat_session;
pub mod command;
pub mod entry;
pub mod event;
pub mod float;
pub mod guide;
pub mod history;
pub mod json_storage;
pub mod library;
pub mod options;
pub mod play_text;
pub mod save;
pub mod scroll;
pub mod session;
pub mod storage;
pub mod text;
pub mod tone;

pub use storage::{
    Done, Effect, Kept, MemoryStorage, Storage, StorageError, keep_effects, keep_session,
    run_effects, run_effects_kept,
};
