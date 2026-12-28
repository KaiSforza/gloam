//! Golden transcripts: fixed games played through the text harness, command by
//! command, compared with what was recorded. They pin the whole game (rules, menus,
//! text) so a refactor that moves code around can prove nothing changed.
//!
//! The command lists are the `*.cmds` files (one command a line) and the transcripts
//! the `*.txt` files, both under `tests/golden/`. `scripts/golden.nu` writes the
//! transcripts again with the built `gloam-play`, after a change that is meant.
//! The transcript is what `gloam-play new` and then `gloam-play do` print, one command
//! at a time (the formatting is `gloam_tui::play::echo` and `finish_text`, which
//! `gloam-play` uses too). A command may be a looking one (`map`, `deck`, ...).
//!
//! The games, and what they are there to pin (each has its own seed):
//! - haunter: the ancient's Bargain, a shop (gray card, removal), `help`, `deck`,
//!   `incense`, a rest (heal), an event with a deck pick, `burn`, `pick H` (Etching Needle).
//! - keeper: the ancient's Gift, a shop (incense), `throw`, `drop`, an event (remove a
//!   card), a rest (upgrade, which shows the card first).
//! - witch: a shop (relic), `relics`, `incense`, an event (transform), `map`, `piles`,
//!   `log`, `end anyway`, `burn` offering cards, `throw`.
//! - breath: a shop (Second Breath), `incense`, and `pick S` when it is played.
//! - defeat: a fight lost by only ending turns (the end of the run, its result).
//! - quick: Quick Play (Haunter), the pool, the free shop.
//! - quick_keeper: Quick Play (Keeper) from the pool through a whole act to the act's end.

use gloam_core::seed::Seed;
use gloam_tui::play::{Game, GameFile, echo, finish_text, parse_character};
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

/// TEMPORARY (removed in H5, with the old harness in tui): this harness still draws the
/// Nerd Font entry icons, which the recorded text no longer has since H4. Delete each
/// private-use character and the one space after it, as scripts/golden-strip-check.nu does.
fn strip_icons(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if matches!(c, ''..='' | '󰀀'..='󿿽') {
            if chars.peek() == Some(&' ') {
                chars.next();
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn golden(name: &str, character: &str, mode: &str, seed: &str, list: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.txt"));
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e} (run scripts/golden.nu)", path.display()));
    let got = strip_icons(&transcript(character, mode, seed, list));
    if got != want {
        let line = got
            .lines()
            .zip(want.lines())
            .position(|(g, w)| g != w)
            .unwrap_or_else(|| got.lines().count().min(want.lines().count()));
        panic!(
            "golden {name} differs from {} at line {} (got {} lines, want {}):\n  got:  {:?}\n  want: {:?}\n\
             (if the change is meant, run scripts/golden.nu)",
            path.display(),
            line + 1,
            got.lines().count(),
            want.lines().count(),
            got.lines().nth(line),
            want.lines().nth(line),
        );
    }
}

/// A game and its test; the seed is spelled as the game spells it (L reads as 1), so
/// `gloam-play new` prints no note about it.
macro_rules! golden_game {
    ($test:ident, $name:literal, $character:literal, $mode:literal, $seed:literal) => {
        #[test]
        fn $test() {
            let list = include_str!(concat!("golden/", $name, ".cmds"));
            golden($name, $character, $mode, $seed, list);
            // A game saved part of the way and loaded plays on to the same text.
            let n = commands(list).len();
            let whole = transcript($character, $mode, $seed, list);
            for at in [1, n / 4, n / 2, n * 3 / 4, n - 1] {
                let again = transcript_saved_at($character, $mode, $seed, list, at);
                assert!(
                    again == whole,
                    "{}: saved after {at} of {n} commands and loaded, the game plays on differently",
                    $name
                );
            }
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
