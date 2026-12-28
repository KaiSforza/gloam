//! Golden transcripts on the headless backend: the same seven games that
//! `crates/tui/tests/golden.rs` plays through the key-driven `App`, played here through
//! `SessionBackend` and compared with the very same recorded text. Until H5 moves them,
//! the command lists (`*.cmds`) and transcripts (`*.txt`) are read from the tui crate.
//!
//! The transcript is what `gloam-play new` and then `gloam-play do` print, one command at a
//! time (the formatting is `echo` and `finish_text`, which `gloam-play` uses too). A game
//! saved after `at` commands, written as JSON and loaded must play on to the same text.
//! The tests are `golden/cases.rs`, shared with `golden_tui.rs`.

use gloam_harness::Game;

include!("golden/cases.rs");
