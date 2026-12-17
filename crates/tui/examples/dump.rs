//! Print what each screen looks like as plain text (no colors).
//!
//! Usage: cargo run -p gloam --example dump -- [SEED] [SCREEN...]
//! Screens: ancient map combat rewards rest shop (default: all).

use gloam_core::seed::Seed;
use gloam_tui::app::App;
use gloam_tui::view;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;

fn text(app: &mut App) -> String {
    let (w, h) = (gloam_tui::MIN_WIDTH, gloam_tui::MIN_HEIGHT);
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..h {
        let line: String = (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect();
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

fn press(app: &mut App, code: KeyCode) {
    app.handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let seed = match args.first().map(|s| s.parse::<Seed>()) {
        Some(Ok(s)) => {
            args.remove(0);
            s
        }
        _ => "K7QM-X2PA".parse().unwrap(),
    };
    let want = |name: &str| args.is_empty() || args.iter().any(|a| a == name);

    let mut app = App::new(seed);
    if want("ancient") {
        println!("=== ancient ===\n{}", text(&mut app));
    }
    press(&mut app, KeyCode::Enter);
    if want("map") {
        println!("=== map ===\n{}", text(&mut app));
    }
    press(&mut app, KeyCode::Enter);
    if want("combat") {
        println!("=== combat ===\n{}", text(&mut app));
    }
    // Win the fight quickly to see rewards.
    if let Some(ui) = app.combat.as_mut() {
        for e in &mut ui.combat.enemies {
            e.hp = 1;
        }
    }
    for _ in 0..80 {
        let Some(ui) = app.combat.as_mut() else { break };
        if ui.is_over() {
            break;
        }
        let discarding = matches!(
            ui.combat.phase,
            gloam_core::combat::Phase::Discarding { .. }
        );
        if ui.targeting.is_some() || discarding {
            press(&mut app, KeyCode::Enter);
        } else if let Some(i) = (0..ui.combat.hand.len()).find(|&i| ui.combat.can_play(i)) {
            ui.select(i);
            press(&mut app, KeyCode::Enter);
        } else {
            press(&mut app, KeyCode::Char('e'));
        }
    }
    press(&mut app, KeyCode::Enter);
    if want("rewards") {
        println!("=== rewards ===\n{}", text(&mut app));
    }
}
