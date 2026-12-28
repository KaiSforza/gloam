//! Golden transcripts on the headless backend: seven scripted games, played through
//! `SessionBackend` and compared with the recorded text. The command lists (`golden/*.cmds`)
//! and the transcripts (`golden/*.txt`) are in `tests/golden`; `scripts/golden.nu` writes
//! the transcripts again with the built `gloam-play`, after a change that is meant.
//!
//! The transcript is what `gloam-play new` and then `gloam-play do` print, one command at a
//! time (the formatting is `echo` and `finish_text`, which `gloam-play` uses too). A game
//! saved after `at` commands, written as JSON and loaded must play on to the same text.
//! The tests are `golden/cases.rs`, shared with `golden_tui.rs`.

use gloam_harness::Game;

include!("golden/cases.rs");
