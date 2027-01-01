//! What the app asks to be kept, after every input of a scripted game: a record for each
//! finished run, then the saved run written or cleared. The list was recorded from the
//! queues the app had before `Effect`s (`unsaved` and `pending_save`); it must not change.
//!
//! `effects.txt` is one readable line per key press. A save shows `ms` and then only the
//! run fields that changed since the last save (`act`, `floor`, `hp`, `gold`, `deck`,
//! `relics`, `fights`, `rolls`, `log`), so a one-field change to a run is a one-line diff.
//! The test does not cover every field of a run; `crates/middle/tests` holds the format
//! fixtures. To re-record after an intended change, run
//! `GLOAM_RECORD=1 cargo test -p gloam --test effects` (no feature is needed; it rewrites
//! `effects.txt`, and with nothing changed it writes the same bytes), read the diff of
//! `effects.txt` and keep it only if it is what you meant.

use gloam_core::seed::Seed;
use gloam_middle::session::Screen;
use gloam_tui::anim::AnimSpeed;
use gloam_tui::app::App;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

const RECORDED: &str = include_str!("effects.txt");

/// What the app queued since the last call, as lines of text.
fn drain(app: &mut App, last: &mut Vec<(&'static str, String)>) -> Vec<String> {
    use gloam_middle::storage::Effect;
    let mut out = Vec::new();
    for effect in app.session.take_effects() {
        out.push(match effect {
            Effect::Record(r) => {
                format!("record {} {} {}", r.entry.seed, r.entry.won, r.entry.score)
            }
            Effect::SaveRun(s) => {
                let r = &s.run;
                let now = vec![
                    ("act", r.act.to_string()),
                    ("floor", r.visited.len().to_string()),
                    ("hp", format!("{}/{}", r.hp, r.max_hp)),
                    ("gold", r.gold.to_string()),
                    ("deck", r.deck.len().to_string()),
                    ("relics", r.relics.len().to_string()),
                    ("fights", r.fights.to_string()),
                    ("rolls", r.rolls.to_string()),
                    ("log", r.log.len().to_string()),
                ];
                let mut line = format!("save ms={}", s.run_ms);
                for (name, value) in &now {
                    if !last.iter().any(|(n, v)| n == name && v == value) {
                        line.push_str(&format!(" {name}={value}"));
                    }
                }
                *last = now;
                line
            }
            Effect::ClearRun => "clear".to_string(),
            Effect::LoadHistory => "history".to_string(),
        });
    }
    out
}

type Last = Vec<(&'static str, String)>;

fn press(app: &mut App, code: KeyCode, out: &mut Vec<String>, tag: &str, last: &mut Last) {
    app.handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
    let drained = drain(app, last);
    // Time passes between inputs.
    app.tick(250);
    out.push(format!("{tag} {code:?}: [{}]", drained.join("; ")));
}

fn script(text: &str, speed: AnimSpeed) -> String {
    let seed: Seed = text.parse().unwrap();
    let mut app = App::new(seed);
    app.set_anim_speed(speed);
    let mut last = Last::new();
    let mut out = vec![format!(
        "start: [{}]",
        drain(&mut app, &mut last).join("; ")
    )];
    for i in 0..80 {
        let tag = format!("{i} {:?}", app.session.screen());
        let keys: Vec<KeyCode> = match app.session.screen() {
            Screen::Combat => {
                let over = app.session.combat.as_ref().is_some_and(|c| c.is_over());
                if over {
                    vec![KeyCode::Enter]
                } else if i % 3 == 0 {
                    vec![KeyCode::Char('e')]
                } else {
                    vec![KeyCode::Char('1'), KeyCode::Enter, KeyCode::Enter]
                }
            }
            Screen::Map => vec![KeyCode::Char('1'), KeyCode::Enter],
            _ if i % 2 == 0 => vec![KeyCode::Char('1'), KeyCode::Enter],
            _ => vec![KeyCode::End, KeyCode::Enter],
        };
        for k in keys {
            press(&mut app, k, &mut out, &tag, &mut last);
        }
        if app.session.quit {
            break;
        }
    }
    // The hero falls; then the screens that follow.
    app.session.combat = None;
    app.session.run.dead = true;
    for k in [KeyCode::Enter, KeyCode::Enter, KeyCode::Enter] {
        press(&mut app, k, &mut out, "dead", &mut last);
    }
    // Back in a run, quitting from the menu of the quit dialog and on exit.
    app.session.on_exit();
    out.push(format!("exit: [{}]", drain(&mut app, &mut last).join("; ")));
    out.join("\n")
}

#[test]
fn the_effects_of_a_scripted_game_are_what_the_old_queues_held() {
    let got = [
        script("3JTR-5BWM", AnimSpeed::Off),
        script("9ZZZ-1111", AnimSpeed::Off),
    ]
    .join("\n====\n");
    if std::env::var_os("GLOAM_RECORD").is_some() {
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/effects.txt"),
            &got,
        )
        .unwrap();
        return;
    }
    assert_eq!(got.trim_end(), RECORDED.trim_end());
}

#[test]
fn the_sqlite_store_does_the_effects_like_the_memory_storage() {
    use gloam_middle::storage::{MemoryStorage, Storage, run_effects};
    use gloam_store::Store;
    let mut sql = Store::open_in_memory().unwrap();
    let mut mem = MemoryStorage::new();
    let mut app = App::new("3JTR-5BWM".parse().unwrap());
    let mut results = Vec::new();
    for storage in [&mut sql as &mut dyn Storage, &mut mem] {
        app.session.queue_save();
        run_effects(storage, app.session.take_effects());
        let saved = storage.load_run().unwrap().expect("a saved run");
        app.session.run.dead = true;
        app.session.record_if_ended();
        app.session.queue_save();
        app.session.history_wanted = true;
        let rows = run_effects(storage, app.session.take_effects()).unwrap();
        results.push((
            saved.run_ms,
            storage.load_run().unwrap().is_none(),
            storage.count().unwrap(),
            rows.len(),
            storage.best(5).unwrap(),
        ));
        // The second storage gets the same again.
        app.session.run.dead = false;
        app.session.recorded = false;
    }
    assert_eq!(results[0], results[1]);
}
