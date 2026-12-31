use gloam_core::seed::Seed;
use gloam_middle::storage::{Done, Effect, Kept, keep_effects};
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

Needs a terminal of at least 150x40.";

struct Args {
    seed: Seed,
    speed: AnimSpeed,
    db: Option<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = std::env::args().skip(1);
    let mut seed = None;
    let mut speed = AnimSpeed::Normal;
    let mut db = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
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
    Ok(Args {
        seed: seed.unwrap_or_else(Seed::random),
        speed,
        db,
    })
}

/// Do what the app has asked to be kept since last time: finished runs, the run in
/// progress (an unchanged one is not rewritten), and the run history. A failure to save
/// must never interrupt the game: it is tried again with the next save, and said once in
/// the notice line.
fn save_runs(app: &mut App, store: &mut Option<Store>, kept: &mut Kept) {
    let effects = app.session.take_effects();
    let done = match store.as_mut() {
        Some(s) => keep_effects(s, effects, kept),
        None => Done {
            history: effects
                .iter()
                .any(|e| matches!(e, Effect::LoadHistory))
                .then(Vec::new),
            error: None,
        },
    };
    if let Some(rows) = done.history {
        app.set_history(rows);
    }
    if let Some(error) = done.error {
        app.session.note_storage_error(&error);
    }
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
            save_runs(app, store, kept);
        }
        let now = Instant::now();
        app.tick(now.duration_since(last).as_millis() as u64);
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
                if let Some(b) = backup {
                    eprintln!("The old database is kept as {}.", b.display());
                }
                return (Some(s), None);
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
    let args = match parse_args() {
        Ok(s) => s,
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

    let mut app = App::main_menu(args.seed);
    app.set_anim_speed(args.speed);
    let mut store = store;
    if let Some(s) = &store {
        app.session.load(s);
    }
    let mut kept = Kept::default();
    let result = run(&mut terminal, &mut app, &mut store, &mut kept);

    let _ = execute!(io::stdout(), DisableMouseCapture);
    ratatui::restore();
    // A win left unrecorded by quitting is kept too.
    app.session.on_exit();
    // The time played is kept even if nothing else changed.
    kept.forget();
    save_runs(&mut app, &mut store, &mut kept);
    if app.session.run_started {
        println!("Seed: {}", app.session.run.seed);
    }
    if let Some(w) = warning {
        eprintln!("warning: {w}");
    }
    if kept.pending() > 0 {
        eprintln!(
            "warning: {} finished run(s) could not be saved.",
            kept.pending()
        );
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
