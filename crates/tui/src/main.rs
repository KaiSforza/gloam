use gloam_core::seed::Seed;
use gloam_tui::app::App;
use gloam_tui::view;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use std::io;
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "\
Gloam: a deck-building roguelike for the terminal.

Usage: gloam [--seed SEED]

Options:
  -s, --seed SEED   Fill the main menu's seed field with this seed (e.g.
                    K7QM-X2PA). A random seed is chosen if omitted. The seed
                    is shown in the top bar and printed when you quit.
  -h, --help        Show this help.

Needs a terminal of at least 150x40.";

fn parse_args() -> Result<Seed, String> {
    let mut args = std::env::args().skip(1);
    let mut seed = None;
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
            other => return Err(format!("unknown argument {other:?}\n\n{USAGE}")),
        }
    }
    Ok(seed.unwrap_or_else(Seed::random))
}

fn run(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> io::Result<()> {
    while !app.quit {
        terminal.draw(|f| view::draw(app, f))?;
        if event::poll(Duration::from_millis(100))? {
            let ev = event::read()?;
            app.handle_event(&ev);
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let seed = match parse_args() {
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
    let result = run(&mut terminal, &mut app);

    let _ = execute!(io::stdout(), DisableMouseCapture);
    ratatui::restore();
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
