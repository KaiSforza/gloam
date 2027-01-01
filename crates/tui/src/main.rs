use gloam_core::seed::Seed;
use gloam_middle::storage::{Kept, keep_session};
use gloam_store::{self as store, Store, StoreError};
use gloam_tui::anim::AnimSpeed;
use gloam_tui::app::App;
use gloam_tui::view;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const USAGE: &str = "\
Gloam: a deck-building roguelike for the terminal.

Usage: gloam [--seed SEED] [--animations off|fast|normal] [--db PATH]

Options:
  -s, --seed SEED   Fill the main menu's seed field with this seed (e.g.
                    K7QM-X2PA). A random seed is chosen if omitted. The seed
                    is shown in the top bar and printed when you quit.
  -a, --animations SPEED
                    Off, fast or normal (the default). Can also be changed on
                    the main menu.
      --no-animations
                    Same as --animations off.
      --db PATH     Keep saves and run history here (a file, or a directory to
                    keep gloam.db in). Otherwise the GLOAM_DB environment variable,
                    then $XDG_DATA_HOME/gloam/gloam.db, then
                    ~/.local/share/gloam/gloam.db.
  -h, --help        Show this help.
  -V, --version     Show the version and the commit it was built from.

Needs a terminal of at least 150x40.";

#[derive(Debug, PartialEq)]
struct Args {
    /// `None`: choose a random one.
    seed: Option<Seed>,
    speed: AnimSpeed,
    db: Option<PathBuf>,
}

#[derive(Debug, PartialEq)]
enum Parsed {
    Help,
    Version,
    Run(Args),
}

/// The command line (without the program name) as what to do, or what is wrong with it.
fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Parsed, String> {
    let mut args = args.into_iter();
    let mut seed = None;
    let mut speed = AnimSpeed::Normal;
    let mut db = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => return Ok(Parsed::Help),
            "-V" | "--version" => return Ok(Parsed::Version),
            "-s" | "--seed" => {
                let value = args.next().ok_or("--seed needs a value")?;
                seed = Some(
                    value
                        .parse::<Seed>()
                        .map_err(|e| format!("bad seed: {e}"))?,
                );
            }
            "--db" => db = Some(PathBuf::from(args.next().ok_or("--db needs a path")?)),
            "--no-animations" => speed = AnimSpeed::Off,
            "-a" | "--animations" => {
                let value = args.next().ok_or("--animations needs a value")?;
                speed = AnimSpeed::parse(&value).ok_or(format!(
                    "bad animation speed {value:?} (off, fast or normal)"
                ))?;
            }
            other => return Err(format!("unknown argument {other:?}\n\n{USAGE}")),
        }
    }
    Ok(Parsed::Run(Args { seed, speed, db }))
}

fn run(
    terminal: &mut ratatui::DefaultTerminal,
    app: &mut App,
    store: &mut Option<Store>,
    kept: &mut Kept,
) -> io::Result<()> {
    let mut last = Instant::now();
    while !app.session.quit {
        terminal.draw(|f| view::draw(app, f))?;
        // Redraw quickly while something moves, lazily otherwise.
        let wait = if app.animating() { 16 } else { 100 };
        if event::poll(Duration::from_millis(wait))? {
            let ev = event::read()?;
            app.handle_event(&ev);
            keep_session(&mut app.session, store.as_mut().map(|s| s as _), kept);
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_millis() as u64;
        app.tick(dt);
        // Time passing is what retries a failed save, even with no input.
        kept.tick(dt);
        keep_session(&mut app.session, store.as_mut().map(|s| s as _), kept);
        last = now;
    }
    Ok(())
}

/// What to do about a database that is newer than this build or unreadable.
#[derive(Debug, PartialEq, Eq)]
enum Choice {
    /// Play without saving; the file is not touched.
    Continue,
    /// Put the old file aside as a backup and start a new database.
    NewDatabase,
}

/// Say what is wrong with the database and ask what to do, on plain terminal
/// lines (before the TUI starts). Anything but `n` is `Continue`, as is no
/// input at all, or not being `interactive` (no prompt is printed then).
fn resolve_store_open(
    path: &Path,
    error: &StoreError,
    input: &mut impl BufRead,
    out: &mut impl Write,
    interactive: bool,
) -> Choice {
    if !interactive {
        return Choice::Continue;
    }
    let _ = writeln!(out, "{}: {error}.", path.display());
    let _ = writeln!(
        out,
        "  [c] continue without saving (the file is left as it is)\n  \
         [n] start a new database (the old file is kept as {}.bak-<time>)",
        path.file_name().unwrap_or_default().to_string_lossy()
    );
    let _ = write!(out, "Choose [c/n]: ");
    let _ = out.flush();
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(n) if n > 0 && line.trim().eq_ignore_ascii_case("n") => Choice::NewDatabase,
        _ => Choice::Continue,
    }
}

/// A store that would not open: a warning, or for a newer or unreadable file,
/// a question first. Returns the store (if any) and the warning to show.
fn open_failed(path: &Path, error: StoreError) -> (Option<Store>, Option<String>) {
    let asked = matches!(error, StoreError::Newer { .. } | StoreError::Broken(_));
    let interactive = io::stdin().is_terminal() && io::stderr().is_terminal();
    let choice = if asked {
        resolve_store_open(
            path,
            &error,
            &mut io::stdin().lock(),
            &mut io::stderr(),
            interactive,
        )
    } else {
        Choice::Continue
    };
    if choice == Choice::NewDatabase {
        match Store::open_replacing(path) {
            Ok((s, backup)) => {
                // A warning, so it is printed again after the screen is left.
                let note = backup.map(|b| format!("the old database is kept as {}", b.display()));
                return (Some(s), note);
            }
            Err(e) => {
                return (
                    None,
                    Some(format!(
                        "can't start a new database at {}: {e}. Nothing will be saved.",
                        path.display()
                    )),
                );
            }
        }
    }
    (
        None,
        Some(format!(
            "can't open {}: {error}. Nothing will be saved.",
            path.display()
        )),
    )
}

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(Parsed::Run(args)) => args,
        Ok(Parsed::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Ok(Parsed::Version) => {
            println!(
                "gloam {}",
                gloam_tui::version_label().trim_start_matches('v')
            );
            return ExitCode::SUCCESS;
        }
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };

    // Saves and history. If they can't be kept the game still runs, but says so
    // here and again on the way out, where it will be seen.
    let (store, warning) = match store::db_path(args.db, |k| std::env::var_os(k)) {
        Ok(path) => match Store::open(&path) {
            Ok(s) => (Some(s), None),
            Err(e) => open_failed(&path, e),
        },
        Err(e) => (None, Some(format!("{e}. Nothing will be saved."))),
    };
    if let Some(w) = &warning {
        eprintln!("warning: {w}");
    }

    let mut terminal = ratatui::init();
    // ratatui's panic hook restores the screen; also release the mouse.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = execute!(io::stdout(), DisableMouseCapture);
        hook(info);
    }));
    let _ = execute!(io::stdout(), EnableMouseCapture);

    let mut app = App::main_menu(args.seed.unwrap_or_else(Seed::random));
    app.set_anim_speed(args.speed);
    // Read once: any non-empty NO_COLOR turns the colours off (no-color.org).
    app.no_color = gloam_tui::theme::no_color_requested(std::env::var_os("NO_COLOR").as_deref());
    let mut store = store;
    if let Some(s) = &store {
        app.session.load(s);
    } else {
        // The warning on stderr is gone behind the screen: say it in the game too.
        app.session.notice = Some(gloam_middle::text::unsaved_notice().to_string());
    }
    let mut kept = Kept::default();
    let result = run(&mut terminal, &mut app, &mut store, &mut kept);

    let _ = execute!(io::stdout(), DisableMouseCapture);
    ratatui::restore();
    // A win left unrecorded by quitting is kept too.
    app.session.on_exit();
    // The time played is kept even if nothing else changed.
    kept.forget();
    // What failed is tried once more, whatever the time.
    kept.retry_now();
    keep_session(&mut app.session, store.as_mut().map(|s| s as _), &mut kept);
    if app.session.run_started {
        println!("Seed: {}", app.session.run.seed);
    }
    if let Some(w) = warning {
        eprintln!("warning: {w}");
    }
    // The screen is gone: what could not be kept is said here, and the exit status is not
    // changed by it.
    for line in kept.report() {
        eprintln!("warning: {line}");
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(answer: &str, interactive: bool) -> (Choice, String) {
        let err = StoreError::Newer {
            found: 99,
            supported: 4,
        };
        let mut out = Vec::new();
        let choice = resolve_store_open(
            Path::new("/x/gloam.db"),
            &err,
            &mut answer.as_bytes(),
            &mut out,
            interactive,
        );
        (choice, String::from_utf8(out).unwrap())
    }

    fn parse(args: &[&str]) -> Result<Parsed, String> {
        parse_args(args.iter().map(|s| s.to_string()))
    }

    fn run_args(args: &[&str]) -> Args {
        match parse(args) {
            Ok(Parsed::Run(a)) => a,
            other => panic!("{args:?}: {other:?}"),
        }
    }

    #[test]
    fn no_arguments_run_with_the_defaults() {
        let a = run_args(&[]);
        assert_eq!(a.seed, None);
        assert_eq!(a.speed, AnimSpeed::Normal);
        assert_eq!(a.db, None);
    }

    #[test]
    fn a_seed_is_parsed_in_both_spellings_and_a_bad_one_is_refused() {
        let want = "K7QM-X2PA".parse::<Seed>().unwrap();
        assert_eq!(run_args(&["--seed", "K7QM-X2PA"]).seed, Some(want));
        assert_eq!(run_args(&["-s", "K7QM-X2PA"]).seed, Some(want));
        assert!(parse(&["-s", "nope"]).unwrap_err().starts_with("bad seed"));
        assert_eq!(parse(&["-s"]).unwrap_err(), "--seed needs a value");
    }

    #[test]
    fn animation_speed_has_three_spellings() {
        assert_eq!(run_args(&["--no-animations"]).speed, AnimSpeed::Off);
        assert_eq!(run_args(&["-a", "off"]).speed, AnimSpeed::Off);
        assert_eq!(run_args(&["--animations", "fast"]).speed, AnimSpeed::Fast);
        assert!(
            parse(&["-a", "slow"])
                .unwrap_err()
                .contains("bad animation speed")
        );
        assert_eq!(parse(&["-a"]).unwrap_err(), "--animations needs a value");
    }

    #[test]
    fn db_takes_a_path() {
        assert_eq!(
            run_args(&["--db", "/x/y.db"]).db,
            Some(PathBuf::from("/x/y.db"))
        );
        assert_eq!(parse(&["--db"]).unwrap_err(), "--db needs a path");
    }

    #[test]
    fn help_and_version_win_and_an_unknown_flag_is_refused_with_the_usage() {
        assert_eq!(parse(&["-h"]), Ok(Parsed::Help));
        assert_eq!(parse(&["--seed", "K7QM-X2PA", "--help"]), Ok(Parsed::Help));
        assert_eq!(parse(&["--version"]), Ok(Parsed::Version));
        assert_eq!(parse(&["-V"]), Ok(Parsed::Version));
        let err = parse(&["--bogus"]).unwrap_err();
        assert!(err.contains("unknown argument \"--bogus\""), "{err}");
        assert!(err.contains("Usage: gloam"), "{err}");
    }

    #[test]
    fn n_starts_a_new_database_and_says_what_is_wrong() {
        let (choice, shown) = ask("n\n", true);
        assert_eq!(choice, Choice::NewDatabase);
        assert!(shown.contains("v99; this build knows v4"), "{shown}");
        assert!(shown.contains("[c]") && shown.contains("[n]"), "{shown}");
        assert_eq!(ask("  N \n", true).0, Choice::NewDatabase);
    }

    #[test]
    fn c_anything_else_and_no_input_continue_without_saving() {
        for answer in ["c\n", "\n", "yes\n", "nn\n", "x", ""] {
            assert_eq!(ask(answer, true).0, Choice::Continue, "{answer:?}");
        }
    }

    #[test]
    fn a_non_interactive_start_does_not_ask() {
        let (choice, shown) = ask("n\n", false);
        assert_eq!(choice, Choice::Continue);
        assert!(shown.is_empty());
    }
}
