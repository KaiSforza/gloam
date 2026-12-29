//! `gloam-play`: play Gloam through plain text, for scripts and agents.
//!
//! A game lives in a file (its seed, character and commands so far); every call
//! plays that file again, adds your commands, and prints what the game looks like.

use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_harness::{
    Backend, Game, GameFile, HELP, INTENTS_CHANGED, SessionBackend, echo, finish_text,
    parse_character,
};
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "\
gloam-play: play Gloam as text.

  gloam-play new FILE [--seed SEED] [--character haunter|keeper|witch]
                          [--mode normal|quick]
      Start a game, kept in FILE. Prints how it begins.
  gloam-play show FILE         Print the game as it is now.
  gloam-play do FILE CMD...    Do commands, one per argument, then print the game.
                               An argument of - reads commands from stdin, one a line.
  gloam-play result FILE       Print the RESULT line (JSON) for the game so far.
  gloam-play help              Print the commands you can give.

Any of them takes --frontend session|tui|gui (session is the default): what plays the
game. tui and gui are there only when gloam-play was built with them.

Commands are quoted so each is one argument, for example:
  gloam-play do g.json 'choose 1' 'node 1' 'play 1 1' 'end'
A command that fails stops the rest and prints why; earlier ones still count.";

/// How a backend starts a game: the seed, the character, whether it is a Quick Play one.
type Make<B> = fn(Seed, Character, bool) -> B;

fn read<B: Backend>(path: &str, make: Make<B>) -> Result<Game<B>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("can't read {path}: {e}"))?;
    let file: GameFile =
        serde_json::from_str(&text).map_err(|e| format!("{path} isn't a game: {e}"))?;
    Game::replay(file, make)
}

fn write<B: Backend>(path: &str, game: &Game<B>) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&game.file).map_err(|e| e.to_string())?;
    std::fs::write(path, text + "\n").map_err(|e| format!("can't write {path}: {e}"))
}

fn finish<B: Backend>(game: &Game<B>) {
    println!("{}", finish_text(game));
}

fn new_game<B: Backend>(args: &[String], make: Make<B>) -> Result<(), String> {
    let mut path = None;
    let mut seed = None;
    let mut typed_seed: Option<String> = None;
    let mut character = Character::Haunter;
    let mut mode = "normal".to_string();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--seed" | "-s" => {
                let v = it.next().ok_or("--seed needs a value")?;
                typed_seed = Some(v.to_uppercase());
                seed = Some(v.parse::<Seed>().map_err(|e| format!("bad seed: {e}"))?);
            }
            "--character" | "-c" => {
                let v = it.next().ok_or("--character needs a value")?;
                character = parse_character(v)
                    .ok_or(format!("unknown character {v:?} (haunter or keeper)"))?;
            }
            "--mode" | "-m" => {
                mode = it.next().ok_or("--mode needs a value")?.to_lowercase();
            }
            other if path.is_none() && !other.starts_with('-') => path = Some(other.to_string()),
            other => return Err(format!("unexpected {other:?}")),
        }
    }
    let path = path.ok_or("new needs a FILE")?;
    if let Some(typed) = &typed_seed
        && typed != &seed.map(|s| s.to_string()).unwrap_or_default()
    {
        println!(
            "(the seed you typed, {typed}, is read as {}: L is 1, O is 0)",
            seed.map(|s| s.to_string()).unwrap_or_default()
        );
    }
    if Path::new(&path).exists() {
        return Err(format!(
            "{path} already exists; pick another name or delete it"
        ));
    }
    let game = Game::start(seed.unwrap_or_else(Seed::random), character, &mode, make)?;
    write(&path, &game)?;
    finish(&game);
    Ok(())
}

/// `choose` followed by a number (a word names its line, so it is never out of date).
fn is_numbered_choose(command: &str) -> bool {
    let mut words = command.split_whitespace();
    words.next() == Some("choose") && words.next().is_some_and(|w| w.parse::<usize>().is_ok())
}

fn do_commands<B: Backend>(path: &str, args: &[String], make: Make<B>) -> Result<(), String> {
    let mut game = read(path, make)?;
    let mut commands = Vec::new();
    for a in args {
        if a == "-" {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|e| e.to_string())?;
            commands.extend(
                text.lines()
                    .map(str::to_string)
                    .filter(|l| !l.trim().is_empty()),
            );
        } else {
            commands.push(a.clone());
        }
    }
    let mut failure = None;
    let mut paused = false;
    let mut lines_moved = false;
    for (n, c) in commands.iter().enumerate() {
        // The player read the screen's lines before this batch. Once a command has moved
        // them, a number is a guess about a screen nobody has seen: stop instead of taking
        // whatever now has that number.
        if lines_moved && is_numbered_choose(c) {
            println!(
                "! paused: the screen's lines changed. {c} and the commands after it did not run; read the screen and choose again."
            );
            write(path, &game)?;
            finish(&game);
            return Ok(());
        }
        let before = game.lines_key();
        match game.apply(c) {
            Ok(said) => {
                lines_moved |= game.lines_key() != before;
                println!("{}", echo(c, &said));
                // The enemies will do something else now: a batch that carries on would be
                // playing on a plan that is out of date. Stop so the screen can be read.
                if said.contains(INTENTS_CHANGED) && n + 1 < commands.len() {
                    paused = true;
                    break;
                }
            }
            Err(e) => {
                failure = Some(format!("{c}: {e}"));
                break;
            }
        }
    }
    write(path, &game)?;
    // The failure goes to the screen too, where it can't be missed: the commands after it
    // did not run.
    if let Some(f) = &failure {
        println!("! stopped at {f} (the commands after it did not run)");
    }
    if paused {
        println!(
            "! paused: enemy intents changed. The commands after it did not run; read the screen and plan again."
        );
    }
    finish(&game);
    match failure {
        Some(f) => Err(format!("stopped at {f}")),
        None => Ok(()),
    }
}

/// The command, on the backend `make` builds.
fn dispatch<B: Backend>(args: &[String], make: Make<B>) -> Result<(), String> {
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help") => println!("{USAGE}\n\n{HELP}"),
        Some("help") => println!("{HELP}"),
        Some("new") => new_game(&args[1..], make)?,
        Some("show") => finish(&read(args.get(1).ok_or("show needs a FILE")?, make)?),
        Some("result") => println!(
            "{}",
            read(args.get(1).ok_or("result needs a FILE")?, make)?.result()
        ),
        Some("do") => do_commands(args.get(1).ok_or("do needs a FILE")?, &args[2..], make)?,
        Some(other) => return Err(format!("unknown command {other:?}\n\n{USAGE}")),
    }
    Ok(())
}

/// Take \`--frontend NAME\` out of the arguments (anywhere in them): the name, if given.
fn take_frontend(args: &mut Vec<String>) -> Result<Option<String>, String> {
    let Some(at) = args.iter().position(|a| a == "--frontend") else {
        return Ok(None);
    };
    if at + 1 >= args.len() {
        return Err("--frontend needs a value (session, tui or gui)".into());
    }
    let name = args.remove(at + 1);
    args.remove(at);
    Ok(Some(name))
}

fn run() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let frontend = take_frontend(&mut args)?;
    match frontend.as_deref().unwrap_or("session") {
        "session" => dispatch(&args, SessionBackend::new),
        #[cfg(feature = "tui")]
        "tui" => dispatch(&args, gloam_harness::TuiBackend::new),
        #[cfg(not(feature = "tui"))]
        "tui" => Err(
            "the tui frontend is not built into this gloam-play (build it with --features tui)"
                .into(),
        ),
        #[cfg(feature = "gui")]
        "gui" => dispatch(&args, gloam_harness::GuiBackend::new),
        #[cfg(not(feature = "gui"))]
        "gui" => Err(
            "the gui frontend is not built into this gloam-play (build it with --features gui)"
                .into(),
        ),
        other => Err(format!("unknown frontend {other:?} (session, tui or gui)")),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
