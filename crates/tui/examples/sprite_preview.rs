//! Prints every frame of a sprite, and its animations' steps, as coloured text, so a picture
//! can be reviewed without running the game. An enemy is shown in its own colours; other
//! sprites in plain text.
//!
//! Usage: cargo run -q -p gloam --example sprite_preview -- ash_wretch
//!   [--no-color] [--only hit] [--moves]
//!   (the name is the file name, `ash_wretch` for `data/enemies/ash_wretch.toml`; `--only`
//!   shows one frame; `--no-color` prints no escape codes, for a pipe or a file; `--moves`
//!   lists the enemy's moves with the animation name of each and its hit count, instead of
//!   the frames)

use gloam_art::{Kind, Sprite};
use gloam_core::effect::Effect;
use gloam_core::enemy::EnemyKind;
use gloam_tui::widgets::{Tone, enemy_lines};
use ratatui::style::{Color, Modifier};
use ratatui::text::Line;

fn snake(kind: &EnemyKind) -> String {
    let text = format!("{kind:?}");
    let mut out = String::new();
    for (i, c) in text.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// A line as text with ANSI colour codes (24-bit), or without them.
fn ansi(line: &Line<'_>, color: bool) -> String {
    let mut out = String::new();
    for span in &line.spans {
        let rgb = match span.style.fg {
            Some(Color::Rgb(r, g, b)) if color => Some((r, g, b)),
            _ => None,
        };
        let bold = color && span.style.add_modifier.contains(Modifier::BOLD);
        if let Some((r, g, b)) = rgb {
            out += &format!("\x1b[38;2;{r};{g};{b}m");
        }
        if bold {
            out += "\x1b[1m";
        }
        out += &span.content;
        if rgb.is_some() || bold {
            out += "\x1b[0m";
        }
    }
    out
}

fn find(name: &str) -> Option<(Kind, &'static Sprite)> {
    Kind::ALL
        .into_iter()
        .chain([Kind::Boss])
        .find_map(|k| {
            let found = gloam_art::all(k).iter().find(|s| s.name == name);
            found.map(|s| (k, *s))
        })
        .or_else(|| {
            let placeholder = Kind::ALL
                .into_iter()
                .find(|k| gloam_art::placeholder(*k).name == name)?;
            Some((placeholder, gloam_art::placeholder(placeholder)))
        })
}

/// Prints each move of an enemy: the animation that is its own, and how many hits it deals (a
/// hit marker for each, in that animation's strike steps).
fn print_moves(kind: EnemyKind) {
    println!("{:<18} {:<20} hits", "move", "its own animation");
    for mv in kind.moves() {
        let (mut hits, mut other) = (0, false);
        for effect in mv.effects() {
            match effect {
                Effect::Damage { hits: n, .. } | Effect::MushAttack { hits: n, .. } => hits += n,
                Effect::DamageFromStatus { .. } => hits += 1,
                _ => {}
            }
            other |= matches!(effect, Effect::Custom(..));
        }
        let own: String = std::iter::once("move_".to_string())
            .chain(mv.name().chars().map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase().to_string()
                } else {
                    "_".to_string()
                }
            }))
            .collect();
        let custom = if other { " (+ a custom effect)" } else { "" };
        println!("{:<18} {own:<20} {hits}{custom}", mv.name());
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let color = !args.iter().any(|a| a == "--no-color");
    let only = args
        .iter()
        .position(|a| a == "--only")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let Some(name) = args
        .iter()
        .find(|a| !a.starts_with("--") && Some(*a) != only.as_ref())
    else {
        eprintln!("usage: sprite_preview <name> [--no-color] [--only <frame>]");
        std::process::exit(2);
    };
    let Some((kind, sprite)) = find(name) else {
        eprintln!("no sprite called {name}");
        std::process::exit(1);
    };
    let enemy = EnemyKind::ALL.into_iter().find(|k| &snake(k) == name);
    if args.iter().any(|a| a == "--moves") {
        match enemy {
            Some(kind) => print_moves(kind),
            None => eprintln!("{name} is not an enemy"),
        }
        return;
    }
    println!(
        "{name} ({kind:?}, {}x{} cells, {} frames)",
        sprite.width,
        sprite.height,
        sprite.frames.len()
    );
    let roles: Vec<String> = sprite
        .palette
        .iter()
        .map(|(c, r)| format!("{c}={r}"))
        .collect();
    println!("palette: {}", roles.join(" "));
    // `idle` first, then the rest by name.
    let mut frames: Vec<_> = sprite.frames.iter().collect();
    frames.sort_by_key(|f| f.name != "idle");
    for frame in frames {
        if only.as_ref().is_some_and(|o| o != frame.name) {
            continue;
        }
        let shared = std::ptr::eq(frame.art, sprite.idle().art) && frame.name != "idle";
        let note = if shared { " (idle's)" } else { "" };
        println!("\n-- frame {}{note}", frame.name);
        match (kind, enemy) {
            (Kind::Enemy, Some(k)) => {
                for line in enemy_lines(frame.art, k, Tone::Normal) {
                    println!("{}", ansi(&line, color));
                }
            }
            _ => {
                for row in frame.art {
                    println!("{row}");
                }
            }
        }
    }
    for anim in sprite.animations {
        let total: u32 = anim.steps.iter().map(|s| s.ms).sum();
        let looped = if anim.looped { ", loop" } else { "" };
        println!("\n-- animation {} ({total} ms{looped})", anim.name);
        for s in anim.steps {
            println!(
                "   {:<10} {:>4} ms   dx {:>3}  dy {:>3}{}",
                s.frame,
                s.ms,
                s.dx,
                s.dy,
                if s.hit { "   HIT" } else { "" }
            );
        }
    }
}
