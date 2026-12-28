//! The text harness on the headless backend: a whole run can be played through commands
//! alone, and a game file plays back exactly. The tests are `play/cases.rs`,
//! shared with `play_tui.rs`, which plays them on the terminal's backend.

use gloam_harness::Game;

include!("play/cases.rs");
