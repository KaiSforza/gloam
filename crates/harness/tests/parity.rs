//! The two backends play the same game: the headless one on `Session`, and the key-driven
//! one on the terminal's `App`. Each of the seven golden command lists is run on both, in
//! lockstep. After every command the text (what `gloam-play do` prints for it) must be
//! equal, and at the end the `Run`, serialized, must be equal.
//!
//! `SessionBackend` does not call `Session::after_input` (a score is recorded, a save is
//! queued), `App` does on every key. So the test calls it on the headless side after every
//! command, as a front end must, and compares what it leaves: the score list, the finished
//! runs not yet written, the save to make and the flags around them (after every command,
//! and the effects at the end). Two more cases: the same refused commands on both (their
//! texts and the screen after each), and a won run that is finished.
//!
//! A mismatch says which command (its number and text) and the first line that differs.

#![cfg(feature = "tui")]

use gloam_core::seed::Seed;
use gloam_harness::{
    Backend, Game, SessionBackend, TuiBackend, echo, finish_text, parse_character,
};
use gloam_middle::session::{Screen, Session};
use std::path::PathBuf;

/// What `gloam-play do FILE CMD` prints for one command that worked. A front end calls
/// `after_input` after every input (`App` does on each key): with `after_input` the headless
/// side does as well.
fn chunk<B: Backend>(
    game: &mut Game<B>,
    command: &str,
    after_input: bool,
) -> Result<String, String> {
    let before = game.file.commands.len();
    let said = game.apply(command);
    // A look or a refusal presses no key, so it is no input: only a command that was done.
    if after_input && game.file.commands.len() > before {
        game.session_mut().after_input();
    }
    let said = said?;
    Ok(format!("{}\n{}\n", echo(command, &said), finish_text(game)))
}

/// What `after_input` leaves, and the flags around it, as text: the score list, the runs not
/// yet written, the save to make, and whether each was done.
fn kept(s: &Session) -> String {
    format!(
        "scores {:?}\nunsaved {:?}\npending save {:?}\n\
         recorded {}, saved on disk {}, started {}, history wanted {}, mode {:?}, screen {:?}",
        s.scores,
        s.unsaved,
        s.pending_save(),
        s.recorded,
        s.saved_on_disk(),
        s.run_started,
        s.history_wanted,
        s.mode,
        s.screen(),
    )
}

fn commands(list: &str) -> Vec<&str> {
    list.lines().filter(|l| !l.trim().is_empty()).collect()
}

fn read(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.cmds"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The effects a game has queued, as text.
fn effects<B: Backend>(game: &mut Game<B>) -> String {
    format!("{:#?}", game.session_mut().take_effects())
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

/// Panic, naming `what`, if `a` (the headless side) and `b` (the terminal's) differ.
fn same(what: &str, a: &str, b: &str) {
    if let Some((line, session_line, tui_line)) = first_difference(a, b) {
        panic!(
            "{what} differs at line {line}:\n  session: {session_line:?}\n  tui:     {tui_line:?}"
        );
    }
}

fn pair(character: &str, mode: &str, seed: &str) -> (Game<SessionBackend>, Game<TuiBackend>) {
    let seed: Seed = seed.parse().unwrap();
    let who = parse_character(character).unwrap();
    (
        Game::new_with_mode(seed, who, mode).unwrap(),
        Game::start(seed, who, mode, TuiBackend::new).unwrap(),
    )
}

fn parity(name: &str, character: &str, mode: &str, seed: &str) {
    let (mut session, mut tui) = pair(character, mode, seed);
    same(
        &format!("{name}: the opening"),
        &finish_text(&session),
        &finish_text(&tui),
    );
    let list = read(name);
    for (i, command) in commands(&list).into_iter().enumerate() {
        let n = i + 1;
        let (a, b) = (
            chunk(&mut session, command, true),
            chunk(&mut tui, command, false),
        );
        let (a, b) = match (a, b) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                panic!("{name}: command {n} ({command:?}): session says {a:?}, tui says {b:?}")
            }
        };
        same(&format!("{name}: command {n} ({command:?})"), &a, &b);
        same(
            &format!("{name}: what is kept after command {n} ({command:?})"),
            &kept(session.session()),
            &kept(tui.session()),
        );
    }
    let run = |s: &Session| serde_json::to_string_pretty(&s.run).unwrap();
    same(
        &format!("{name}: the final Run"),
        &run(session.session()),
        &run(tui.session()),
    );
    same(
        &format!("{name}: the effects at the end"),
        &effects(&mut session),
        &effects(&mut tui),
    );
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

/// Commands that a game refuses, or does nothing with, wherever it stands.
const REFUSED: [&str; 12] = [
    "play 1 9",
    "play 9",
    "discard 9",
    "throw 1",
    "burn 1",
    "drop 9",
    "choose 9",
    "pick 1",
    "node 9",
    "continue",
    "end",
    "frobnicate",
];

/// How many of `list`'s commands a headless game does before it is on `screen`.
fn commands_until(character: &str, mode: &str, seed: &str, list: &str, screen: Screen) -> usize {
    let (mut game, _) = pair(character, mode, seed);
    let list = commands(list);
    (0..=list.len())
        .find(|&n| {
            if n > 0 {
                game.apply(list[n - 1]).unwrap();
            }
            game.session().screen() == screen
        })
        .unwrap_or_else(|| panic!("the game never reaches {screen:?}"))
}

#[test]
fn refusals_read_alike() {
    // Where to try them: at the start, on the map, in a fight, and once the run is lost.
    let games = [
        ("haunter", "haunter", "3ABC-DEF4", None),
        ("haunter", "haunter", "3ABC-DEF4", Some(Screen::Map)),
        ("haunter", "haunter", "3ABC-DEF4", Some(Screen::Combat)),
        ("defeat", "witch", "9WX2-YZ3A", Some(Screen::GameOver)),
    ];
    for (name, character, seed, at) in games {
        let list = read(name);
        let count = at.map_or(0, |s| commands_until(character, "normal", seed, &list, s));
        let (mut session, mut tui) = pair(character, "normal", seed);
        for command in &commands(&list)[..count] {
            chunk(&mut session, command, true).unwrap();
            chunk(&mut tui, command, false).unwrap();
        }
        let place = format!("{name} {at:?}");
        for command in REFUSED {
            let done = session.file.commands.len();
            let (a, b) = (session.apply(command), tui.apply(command));
            if session.file.commands.len() > done {
                session.session_mut().after_input();
            }
            let what = format!("{place}: {command:?}");
            assert_eq!(a, b, "{what}: what was said");
            same(&what, &finish_text(&session), &finish_text(&tui));
            same(&what, &kept(session.session()), &kept(tui.session()));
        }
        same(
            &format!("{place}: the Run after the refusals"),
            &serde_json::to_string_pretty(&session.session().run).unwrap(),
            &serde_json::to_string_pretty(&tui.session().run).unwrap(),
        );
    }
}

/// No golden list ends in a win, so a run is set to the victory screen, as the middle's
/// tests do, and finished.
#[test]
fn a_win_is_finished_alike() {
    let (mut session, mut tui) = pair("haunter", "normal", "3ABC-DEF4");
    let win = |s: &mut Session| {
        s.run.offers.clear();
        s.run.rewards = None;
        s.run.won = true;
        s.run.act_complete = true;
        s.run.room = None;
    };
    win(session.session_mut());
    win(tui.session_mut());
    assert_eq!(session.session().screen(), Screen::Victory);
    assert_eq!(tui.session().screen(), Screen::Victory);
    same(
        "the victory screen",
        &finish_text(&session),
        &finish_text(&tui),
    );
    let (a, b) = (
        chunk(&mut session, "choose 1", true).unwrap(),
        chunk(&mut tui, "choose 1", false).unwrap(),
    );
    same("finishing the run", &a, &b);
    same(
        "what is kept after finishing the run",
        &kept(session.session()),
        &kept(tui.session()),
    );
    assert!(session.is_over() && tui.is_over(), "the run is still going");
    assert!(
        session.session().recorded && tui.session().recorded,
        "the win was not recorded"
    );
    let (a, b) = (effects(&mut session), effects(&mut tui));
    assert!(a.contains("Record"), "no record of the win: {a}");
    same("the effects of a win", &a, &b);
}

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
            chunk(&mut game, c, false).unwrap();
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
