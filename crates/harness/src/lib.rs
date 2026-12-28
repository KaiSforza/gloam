//! The text harness: play Gloam with no screen, text in and text out, for scripts and AI
//! players. A [`Game`] reads commands (`play 2 1`, `choose 1`, `end`, ...), has a
//! [`Backend`] do them and builds the text from the game's [`Session`]. The default
//! [`SessionBackend`] plays `gloam_middle::Session` directly; nothing of a terminal is
//! involved.
//!
//! The `gloam-play` binary is a thin command line over [`Game`] (`new`, `show`, `do`,
//! `result`, `help`).
//!
//! [`Session`]: gloam_middle::session::Session

mod action;
mod backend;
mod game;
// TEMPORARY (H4 deletes it, with the glyphs in the recorded transcripts).
mod glyphs;
mod looks;
mod result;
mod text;
mod words;

pub use action::{Action, Choice, Look};
#[cfg(feature = "gui")]
pub use backend::GuiBackend;
#[cfg(feature = "tui")]
pub use backend::TuiBackend;
pub use backend::{Backend, SessionBackend};
pub use game::{Game, GameFile, INTENTS_CHANGED, parse_character};
pub use looks::look;
pub use result::result;
pub use text::{HELP, echo, entry_text, finish_text, view};
