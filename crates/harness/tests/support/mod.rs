//! What the tests that play on the terminal's backend share: the constructors a
//! `Game<TuiBackend>` has here, named as `Game`'s own (which are `SessionBackend`'s), so
//! the same test source plays on either. A trait, not inherent functions, so that building
//! the harness with `--features tui` leaves `Game::new` as it is for everyone else.

// Each test file uses some of it.
#![allow(dead_code)]

use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_harness::{Game as Generic, GameFile, TuiBackend};

pub type Game = Generic<TuiBackend>;

pub trait Make: Sized {
    fn new(seed: Seed, character: Character) -> Self;
    fn new_with_mode(seed: Seed, character: Character, mode: &str) -> Result<Self, String>;
    fn load(file: GameFile) -> Result<Self, String>;
}

impl Make for Game {
    fn new(seed: Seed, character: Character) -> Game {
        Game::new_with_mode(seed, character, "normal").expect("normal is a mode")
    }

    fn new_with_mode(seed: Seed, character: Character, mode: &str) -> Result<Game, String> {
        Generic::start(seed, character, mode, TuiBackend::new)
    }

    fn load(file: GameFile) -> Result<Game, String> {
        Generic::replay(file, TuiBackend::new)
    }
}
