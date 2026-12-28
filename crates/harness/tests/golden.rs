//! Golden transcripts on the headless backend: the same seven games that
//! `crates/tui/tests/golden.rs` plays through the key-driven `App`, played here through
//! `SessionBackend` and compared with the very same recorded text. Until H5 moves them,
//! the command lists (`*.cmds`) and transcripts (`*.txt`) are read from the tui crate.
//!
//! The transcript is what `gloam-play new` and then `gloam-play do` print, one command at a
//! time (the formatting is `echo` and `finish_text`, which `gloam-play` uses too). A game
//! saved after `at` commands, written as JSON and loaded must play on to the same text.

use gloam_core::seed::Seed;
use gloam_harness::{Game, GameFile, echo, finish_text, parse_character};
use std::path::PathBuf;

/// What `gloam-play do FILE CMD` prints for one command that worked.
fn chunk(game: &mut Game, command: &str) -> String {
    let said = game
        .apply(command)
        .unwrap_or_else(|e| panic!("{command:?} failed: {e}"));
    format!("{}\n{}\n", echo(command, &said), finish_text(game))
}

fn new_game(character: &str, mode: &str, seed: &str) -> Game {
    let seed: Seed = seed.parse().unwrap();
    let who = parse_character(character).unwrap();
    Game::new_with_mode(seed, who, mode).unwrap()
}

fn commands(list: &str) -> Vec<&str> {
    list.lines().filter(|l| !l.trim().is_empty()).collect()
}

/// What `gloam-play new` prints.
fn opening(game: &Game) -> String {
    format!("{}\n", finish_text(game))
}

fn transcript(character: &str, mode: &str, seed: &str, list: &str) -> String {
    let mut game = new_game(character, mode, seed);
    let mut out = opening(&game);
    for command in commands(list) {
        out.push_str(&chunk(&mut game, command));
    }
    out
}

/// The same game, saved after `at` commands, written as JSON, loaded and played on.
fn transcript_saved_at(character: &str, mode: &str, seed: &str, list: &str, at: usize) -> String {
    let mut game = new_game(character, mode, seed);
    let mut out = opening(&game);
    let list = commands(list);
    for command in &list[..at] {
        out.push_str(&chunk(&mut game, command));
    }
    let seen = game.view();
    let json = serde_json::to_string_pretty(&game.file).unwrap();
    let mut game = Game::load(serde_json::from_str::<GameFile>(&json).unwrap()).unwrap();
    assert_eq!(
        game.view(),
        seen,
        "loading after {at} commands changed the screen"
    );
    for command in &list[at..] {
        out.push_str(&chunk(&mut game, command));
    }
    out
}

fn golden_path(name: &str, extension: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../tui/tests/golden")
        .join(format!("{name}.{extension}"))
}

fn read(name: &str, extension: &str) -> String {
    let path = golden_path(name, extension);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn golden(name: &str, character: &str, mode: &str, seed: &str) {
    let list = read(name, "cmds");
    let want = read(name, "txt");
    let got = transcript(character, mode, seed, &list);
    if got != want {
        let line = got
            .lines()
            .zip(want.lines())
            .position(|(g, w)| g != w)
            .unwrap_or_else(|| got.lines().count().min(want.lines().count()));
        panic!(
            "golden {name} differs from {} at line {} (got {} lines, want {}):\n  got:  {:?}\n  want: {:?}",
            golden_path(name, "txt").display(),
            line + 1,
            got.lines().count(),
            want.lines().count(),
            got.lines().nth(line),
            want.lines().nth(line),
        );
    }
    // A game saved part of the way and loaded plays on to the same text.
    let n = commands(&list).len();
    for at in [1, n / 4, n / 2, n * 3 / 4, n - 1] {
        let again = transcript_saved_at(character, mode, seed, &list, at);
        assert!(
            again == got,
            "{name}: saved after {at} of {n} commands and loaded, the game plays on differently"
        );
    }
}

/// A game and its test; the seed is spelled as the game spells it (L reads as 1).
macro_rules! golden_game {
    ($test:ident, $name:literal, $character:literal, $mode:literal, $seed:literal) => {
        #[test]
        fn $test() {
            golden($name, $character, $mode, $seed);
        }
    };
}

golden_game!(
    the_haunter_game_is_unchanged,
    "haunter",
    "haunter",
    "normal",
    "3ABC-DEF4"
);
golden_game!(
    the_keeper_game_is_unchanged,
    "keeper",
    "keeper",
    "normal",
    "6FG7-HJ8K"
);
golden_game!(
    the_witch_game_is_unchanged,
    "witch",
    "witch",
    "normal",
    "4NP5-QR6S"
);
golden_game!(
    the_breath_game_is_unchanged,
    "breath",
    "keeper",
    "normal",
    "4A2B-C4D7"
);
golden_game!(
    the_lost_game_is_unchanged,
    "defeat",
    "witch",
    "normal",
    "9WX2-YZ3A"
);
golden_game!(
    the_quick_play_game_is_unchanged,
    "quick",
    "haunter",
    "quick",
    "4K1M-7PQR"
);
golden_game!(
    the_quick_keeper_game_is_unchanged,
    "quick_keeper",
    "keeper",
    "quick",
    "5MNP-2XYZ"
);
