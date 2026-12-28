//! The same play tests as `play.rs`, on the terminal's backend (`TuiBackend`, which presses
//! keys on the real `App`): the source is `play/cases.rs`, shared.

#![cfg(feature = "tui")]

mod support;

use support::{Game, Make};

include!("play/cases.rs");
