//! The golden transcripts on the terminal's backend (`TuiBackend`, which presses keys on
//! the real `App`): the source is `golden/cases.rs`, shared with `golden.rs`.

#![cfg(feature = "tui")]

mod support;

use support::{Game, Make};

include!("golden/cases.rs");
