use gloam_core::score::ScoreEntry;
use gloam_core::seed::Seed;
use gloam_tui::anim::AnimSpeed;
use gloam_tui::app::App;
use gloam_tui::view;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const USAGE: &str = "\
Gloam: a deck-building roguelike for the terminal.

Usage: gloam [--seed SEED] [--animations off|fast|normal]

Options:
  -s, --seed SEED   Fill the main menu's seed field with this seed (e.g.
                    K7QM-X2PA). A random seed is chosen if omitted. The seed
                    is shown in the top bar and printed when you quit.
  -a, --animations SPEED
                    Off, fast or normal (the default). Can also be changed on
                    the main menu.
      --no-animations
                    Same as --animations off.
  -h, --help        Show this help.

Needs a terminal of at least 150x40.";

fn parse_args() -> Result<(Seed, AnimSpeed), String> {
    let mut args = std::env::args().skip(1);
    let mut seed = None;
    let mut speed = AnimSpeed::Normal;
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
    Ok((seed.unwrap_or_else(Seed::random), speed))
}

/// Finished runs are kept in this file, in the directory the game is run from.
const SCORE_FILE: &str = "gloam-scores.tsv";

fn load_scores(app: &mut App) {
    let Ok(text) = std::fs::read_to_string(SCORE_FILE) else {
        return;
    };
    for entry in text.lines().filter_map(ScoreEntry::parse) {
        app.add_score(entry);
    }
}

/// Append what the app has recorded since last time. A failure to write
/// must never interrupt the game, so it is ignored.
fn save_scores(app: &mut App) {
    if app.unsaved.is_empty() {
        return;
    }
    let lines: String = app.unsaved.drain(..).map(|e| e.to_line() + "\n").collect();
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(SCORE_FILE)
    {
        let _ = f.write_all(lines.as_bytes());
    }
}

fn run(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> io::Result<()> {
    let mut last = Instant::now();
    while !app.quit {
        terminal.draw(|f| view::draw(app, f))?;
        // Redraw quickly while something moves, lazily otherwise.
        let wait = if app.animating() { 16 } else { 100 };
        if event::poll(Duration::from_millis(wait))? {
            let ev = event::read()?;
            app.handle_event(&ev);
            save_scores(app);
        }
        let now = Instant::now();
        app.tick(now.duration_since(last).as_millis() as u64);
        last = now;
    }
    Ok(())
}

fn main() -> ExitCode {
    let (seed, speed) = match parse_args() {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };

    let mut terminal = ratatui::init();
    // ratatui's panic hook restores the screen; also release the mouse.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = execute!(io::stdout(), DisableMouseCapture);
        hook(info);
    }));
    let _ = execute!(io::stdout(), EnableMouseCapture);

    let mut app = App::main_menu(seed);
    app.set_anim_speed(speed);
    load_scores(&mut app);
    let result = run(&mut terminal, &mut app);

    let _ = execute!(io::stdout(), DisableMouseCapture);
    ratatui::restore();
    // A win left unrecorded by quitting is kept too.
    app.on_exit();
    save_scores(&mut app);
    if app.run_started {
        println!("Seed: {}", app.run.seed);
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
