use gloam_core::seed::Seed;
use gloam_tui::anim::AnimSpeed;
use gloam_tui::app::{App, SaveOp};
use gloam_tui::store::{self, Store};
use gloam_tui::view;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use std::io;
use std::path::PathBuf;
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

Needs a terminal of at least 150x42.";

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

/// Write what the app has recorded since last time. A failure to save must
/// never interrupt the game, so it is ignored.
fn save_runs(app: &mut App, store: &mut Option<Store>, last: &mut Option<String>) {
    let Some(s) = store.as_mut() else {
        app.unsaved.clear();
        app.pending_save = None;
        return;
    };
    for record in app.unsaved.drain(..) {
        let _ = s.save(&record);
    }
    // The run in progress is kept up to date; an unchanged one is not rewritten.
    match app.pending_save.take() {
        Some(SaveOp::Write(saved)) => {
            let state = serde_json::to_string(&saved.run).ok();
            if state != *last && s.save_run(&saved).is_ok() {
                *last = state;
            }
        }
        Some(SaveOp::Clear) if s.clear_run().is_ok() => *last = None,
        Some(SaveOp::Clear) => {}
        None => {}
    }
}

fn run(
    terminal: &mut ratatui::DefaultTerminal,
    app: &mut App,
    store: &mut Option<Store>,
    kept: &mut Option<String>,
) -> io::Result<()> {
    let mut last = Instant::now();
    while !app.quit {
        terminal.draw(|f| view::draw(app, f))?;
        // Redraw quickly while something moves, lazily otherwise.
        let wait = if app.animating() { 16 } else { 100 };
        if event::poll(Duration::from_millis(wait))? {
            let ev = event::read()?;
            app.handle_event(&ev);
            save_runs(app, store, kept);
            if app.history_wanted {
                let rows = store.as_ref().and_then(|s| s.runs().ok());
                app.set_history(rows.unwrap_or_default());
            }
        }
        let now = Instant::now();
        app.tick(now.duration_since(last).as_millis() as u64);
        last = now;
    }
    Ok(())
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
            Err(e) => (
                None,
                Some(format!(
                    "can't open {}: {e}. Nothing will be saved.",
                    path.display()
                )),
            ),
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
        for entry in s.best(5).unwrap_or_default() {
            app.add_score(entry);
        }
        app.resume = s.load_run().ok().flatten();
    }
    let mut last = None;
    let result = run(&mut terminal, &mut app, &mut store, &mut last);

    let _ = execute!(io::stdout(), DisableMouseCapture);
    ratatui::restore();
    // A win left unrecorded by quitting is kept too.
    app.on_exit();
    // The time played is kept even if nothing else changed.
    last = None;
    save_runs(&mut app, &mut store, &mut last);
    if app.run_started {
        println!("Seed: {}", app.run.seed);
    }
    if let Some(w) = warning {
        eprintln!("warning: {w}");
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
