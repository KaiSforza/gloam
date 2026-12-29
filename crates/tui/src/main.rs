use gloam_core::seed::Seed;
use gloam_middle::storage::{Effect, Kept, run_effects_kept};
use gloam_store::{self as store, Store};
use gloam_tui::anim::AnimSpeed;
use gloam_tui::app::App;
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
/// must never interrupt the game, so it is ignored.
fn save_runs(app: &mut App, store: &mut Option<Store>, kept: &mut Kept) {
    let effects = app.session.take_effects();
    let history = match store.as_mut() {
        Some(s) => run_effects_kept(s, effects, kept),
        None => effects
            .iter()
            .any(|e| matches!(e, Effect::LoadHistory))
            .then(Vec::new),
    };
    if let Some(rows) = history {
        app.set_history(rows);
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
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
