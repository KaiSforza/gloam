//! `gloam-play`: play Gloam through plain text, for scripts and agents.
//!
//! A game lives in a file (its seed, character and commands so far); every call
//! plays that file again, adds your commands, and prints what the game looks like.

use gloam_core::seed::Seed;
use gloam_tui::play::{Game, GameFile, HELP, parse_character};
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
  gloam-play resume FILE       Do the commands a batch left undone when it paused.
  gloam-play result FILE       Print the RESULT line (JSON) for the game so far.
  gloam-play help              Print the commands you can give.

Commands are quoted so each is one argument, for example:
  gloam-play do g.json 'choose 1' 'node 1' 'play 1 1' 'end'
A command that fails stops the rest and prints why; earlier ones still count.";

fn read(path: &str) -> Result<Game, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("can't read {path}: {e}"))?;
    let file: GameFile =
        serde_json::from_str(&text).map_err(|e| format!("{path} isn't a game: {e}"))?;
    Game::load(file)
}

fn write(path: &str, game: &Game) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&game.file).map_err(|e| e.to_string())?;
    std::fs::write(path, text + "\n").map_err(|e| format!("can't write {path}: {e}"))
}

fn finish(game: &Game) {
    println!("{}", game.view());
    if game.is_over() || game.app.run.dead {
        println!("{}", game.result());
    }
}

fn new_game(args: &[String]) -> Result<(), String> {
    let mut path = None;
    let mut seed = None;
    let mut typed_seed: Option<String> = None;
    let mut character = gloam_core::character::Character::Haunter;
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
    let game = Game::new_with_mode(seed.unwrap_or_else(Seed::random), character, &mode)?;
    write(&path, &game)?;
    finish(&game);
    Ok(())
}

fn do_commands(path: &str, args: &[String]) -> Result<(), String> {
    let mut game = read(path)?;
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
    // A batch started now makes any batch left waiting stale.
    let queue_path = format!("{path}.queue");
    let _ = std::fs::remove_file(&queue_path);
    let mut failure = None;
    let mut paused = false;
    for (n, c) in commands.iter().enumerate() {
        match game.apply(c) {
            Ok(said) => {
                println!("> {c}");
                if !said.is_empty() {
                    println!(
                        "{}",
                        said.lines()
                            .map(|l| format!("  {l}"))
                            .collect::<Vec<_>>()
                            .join("\n")
                    );
                }
                // The enemies will do something else now: a batch that carries on would be
                // playing on a plan that is out of date. Stop so the screen can be read.
                if said.contains(gloam_tui::play::INTENTS_CHANGED) && n + 1 < commands.len() {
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

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help") => println!("{USAGE}\n\n{HELP}"),
        Some("help") => println!("{HELP}"),
        Some("new") => new_game(&args[1..])?,
        Some("show") => finish(&read(args.get(1).ok_or("show needs a FILE")?)?),
        Some("result") => println!(
            "{}",
            read(args.get(1).ok_or("result needs a FILE")?)?.result()
        ),
        Some("do") => do_commands(args.get(1).ok_or("do needs a FILE")?, &args[2..])?,
        Some("resume") => {
            let path = args.get(1).ok_or("resume needs a FILE")?;
            let queue = format!("{path}.queue");
            let text = std::fs::read_to_string(&queue)
                .map_err(|_| "nothing is waiting: a batch only waits after a pause".to_string())?;
            let commands: Vec<String> = text.lines().map(str::to_string).collect();
            do_commands(path, &commands)?
        }
        Some(other) => return Err(format!("unknown command {other:?}\n\n{USAGE}")),
    }
    Ok(())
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
