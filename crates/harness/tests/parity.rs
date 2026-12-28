//! The two backends play the same game: the headless one on `Session`, and the key-driven
//! one on the terminal's `App`. Each of the seven golden command lists is run on both, in
//! lockstep. After every command the text (what `gloam-play do` prints for it) must be
//! equal, and at the end the `Run`, serialized, must be equal.
//!
//! `SessionBackend` does not call `Session::after_input` (a score is recorded, a save is
//! queued), `App` does on every key: so scores and pending saves are not compared. The
//! `Run` is, and any change `after_input` makes to it would show.
//!
//! A mismatch says which command (its number and text) and the first line that differs.

#![cfg(feature = "tui")]

use gloam_core::seed::Seed;
use gloam_harness::{
    Backend, Game, SessionBackend, TuiBackend, echo, finish_text, parse_character,
};
use std::path::PathBuf;

/// What `gloam-play do FILE CMD` prints for one command that worked.
fn chunk<B: Backend>(game: &mut Game<B>, command: &str) -> Result<String, String> {
    let said = game.apply(command)?;
    Ok(format!("{}\n{}\n", echo(command, &said), finish_text(game)))
}

fn commands(list: &str) -> Vec<&str> {
    list.lines().filter(|l| !l.trim().is_empty()).collect()
}

fn read(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../tui/tests/golden")
        .join(format!("{name}.cmds"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The first line where `a` and `b` differ, with the line number from 1 and both lines.
fn first_difference(a: &str, b: &str) -> Option<(usize, String, String)> {
    let (mut a, mut b) = (a.lines(), b.lines());
    (1..).find_map(|n| match (a.next(), b.next()) {
        (None, None) => Some(None),
        (x, y) if x == y => None,
        (x, y) => Some(Some((
            n,
            x.unwrap_or("<no line>").to_string(),
            y.unwrap_or("<no line>").to_string(),
        ))),
    })?
}

fn parity(name: &str, character: &str, mode: &str, seed: &str) {
    let seed: Seed = seed.parse().unwrap();
    let who = parse_character(character).unwrap();
    let mut session: Game<SessionBackend> = Game::new_with_mode(seed, who, mode).unwrap();
    let mut tui = Game::start(seed, who, mode, TuiBackend::new).unwrap();
    assert_eq!(
        first_difference(&finish_text(&session), &finish_text(&tui)),
        None,
        "{name}: the two games do not begin alike"
    );
    let list = read(name);
    for (i, command) in commands(&list).into_iter().enumerate() {
        let (a, b) = (chunk(&mut session, command), chunk(&mut tui, command));
        let (a, b) = match (a, b) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => panic!(
                "{name}: command {} ({command:?}): session says {a:?}, tui says {b:?}",
                i + 1
            ),
        };
        if let Some((line, session_line, tui_line)) = first_difference(&a, &b) {
            panic!(
                "{name}: command {} ({command:?}) differs at line {line}:\n  session: {session_line:?}\n  tui:     {tui_line:?}",
                i + 1
            );
        }
    }
    let run = |s: &gloam_middle::session::Session| serde_json::to_string_pretty(&s.run).unwrap();
    let (a, b) = (run(session.session()), run(tui.session()));
    if let Some((line, session_line, tui_line)) = first_difference(&a, &b) {
        panic!(
            "{name}: the final Run differs at line {line}:\n  session: {session_line:?}\n  tui:     {tui_line:?}"
        );
    }
}

macro_rules! parity_game {
    ($test:ident, $name:literal, $character:literal, $mode:literal, $seed:literal) => {
        #[test]
        fn $test() {
            parity($name, $character, $mode, $seed);
        }
    };
}

parity_game!(
    haunter_plays_alike,
    "haunter",
    "haunter",
    "normal",
    "3ABC-DEF4"
);
parity_game!(
    keeper_plays_alike,
    "keeper",
    "keeper",
    "normal",
    "6FG7-HJ8K"
);
parity_game!(witch_plays_alike, "witch", "witch", "normal", "4NP5-QR6S");
parity_game!(
    breath_plays_alike,
    "breath",
    "keeper",
    "normal",
    "4A2B-C4D7"
);
parity_game!(defeat_plays_alike, "defeat", "witch", "normal", "9WX2-YZ3A");
parity_game!(quick_plays_alike, "quick", "haunter", "quick", "4K1M-7PQR");
parity_game!(
    quick_keeper_plays_alike,
    "quick_keeper",
    "keeper",
    "quick",
    "5MNP-2XYZ"
);

/// How long one whole golden game takes on each backend (information, not a gate): run
/// with `cargo test -p gloam-harness --features tui --test parity -- --ignored --nocapture`.
#[test]
#[ignore = "timing, for information"]
fn how_long_a_whole_game_takes() {
    use std::time::Instant;
    let seed: Seed = "3ABC-DEF4".parse().unwrap();
    let who = parse_character("haunter").unwrap();
    let list = read("haunter");
    fn play<B: Backend>(mut game: Game<B>, list: &str) -> std::time::Duration {
        let start = Instant::now();
        commands(list).into_iter().for_each(|c| {
            chunk(&mut game, c).unwrap();
        });
        start.elapsed()
    }
    // The mean of 20 games.
    let runs = 20;
    let a = (0..runs)
        .map(|_| play(Game::new_with_mode(seed, who, "normal").unwrap(), &list))
        .sum::<std::time::Duration>()
        / runs;
    let b = (0..runs)
        .map(|_| {
            play(
                Game::start(seed, who, "normal", TuiBackend::new).unwrap(),
                &list,
            )
        })
        .sum::<std::time::Duration>()
        / runs;
    println!(
        "session {a:?}, tui {b:?}, tui/session {:.2}",
        b.as_secs_f64() / a.as_secs_f64()
    );
}
