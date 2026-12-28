//! The golden playthrough: one scripted game played as `Command`s on a bare `Session`,
//! and again as key presses on the `App`. The two must end in the same `Run`.
//!
//! The script is a little strategy that looks only at the game (never at the screen's
//! drawing): it takes the first thing offered, plays the first card it can, and walks to the
//! first node of the map. Each step is a [`Step`], done once as commands and once as keys.

use gloam_core::combat::Phase;
use gloam_core::seed::Seed;
use gloam_middle::combat_session::CombatSession;
use gloam_middle::command::{CombatCommand, Command};
use gloam_middle::session::{Fight, Screen, Session};
use gloam_tui::anim::AnimSpeed;
use gloam_tui::app::App;
use gloam_tui::view::PLANT_MS;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use std::collections::HashSet;

/// Rooms walked into before the script stops.
const MOVES: usize = 7;
const STEP_LIMIT: usize = 4000;

fn seed(text: &str) -> Seed {
    text.parse().unwrap()
}

#[derive(Debug, Clone, Copy)]
enum Step {
    /// Do the entry at this place of the screen's list.
    Entry(usize, Command),
    /// Walk to the first node that can be entered.
    Node,
    /// Highlight the card at this place and play it.
    PlayAt(usize),
    /// Take the offered card at this place.
    Offered(usize),
    /// Play the card being aimed at the first enemy.
    Confirm,
    EndTurn,
    /// The fight is won or lost: hand it back to the run.
    Finish,
    Stop,
}

#[derive(Default)]
struct Script {
    moves: usize,
    /// What was chosen on this screen already (so the script moves on).
    tried: HashSet<String>,
    /// The screens that were seen.
    seen: HashSet<Screen>,
    steps: usize,
}

impl Script {
    fn next<C: Fight>(&mut self, s: &Session<C>) -> Step {
        self.steps += 1;
        assert!(
            self.steps < STEP_LIMIT,
            "the script is stuck on {:?}",
            s.screen()
        );
        let screen = s.screen();
        self.seen.insert(screen);
        match screen {
            Screen::Combat => {
                let fight = s.combat.as_ref().unwrap().session();
                let c = &fight.combat;
                if fight.is_over() {
                    return Step::Finish;
                }
                assert_ne!(
                    c.phase,
                    Phase::PickingIncense,
                    "the script keeps no incense"
                );
                if fight.offered().is_some() {
                    return Step::Offered(0);
                }
                if fight.targeting.is_some() {
                    return Step::Confirm;
                }
                if matches!(
                    c.phase,
                    Phase::Discarding { .. } | Phase::PickingCard { .. }
                ) {
                    return Step::PlayAt(0);
                }
                match (0..c.hand.len()).find(|&i| c.can_play(i)) {
                    Some(i) => Step::PlayAt(i),
                    None => Step::EndTurn,
                }
            }
            Screen::Map => {
                if self.moves == MOVES {
                    return Step::Stop;
                }
                self.moves += 1;
                self.tried.clear();
                Step::Node
            }
            Screen::GameOver | Screen::Victory => Step::Stop,
            Screen::Title | Screen::NewRun | Screen::Library | Screen::History => {
                panic!("left the run")
            }
            _ => {
                let entries = s.entries();
                let enabled: Vec<usize> =
                    (0..entries.len()).filter(|&i| entries[i].enabled).collect();
                let first = enabled[0];
                let key = format!("{screen:?} {:?}", entries[first].choice);
                // The first thing offered once; then the way out (the last entry).
                let k = if self.tried.insert(key) {
                    first
                } else {
                    *enabled.last().unwrap()
                };
                Step::Entry(k, entries[k].choice)
            }
        }
    }
}

// ---- as commands ------------------------------------------------------------------

fn as_commands(s: &mut Session<CombatSession>, step: Step) -> bool {
    let combat = Command::Combat;
    match step {
        Step::Entry(_, choice) => {
            s.apply(choice);
        }
        Step::Node => {
            let id = s.available_nodes()[0];
            s.apply(Command::EnterNode(id));
        }
        Step::PlayAt(i) => {
            s.apply(combat(CombatCommand::Select(i)));
            s.apply(combat(CombatCommand::PlaySelected));
        }
        Step::Offered(i) => {
            s.apply(combat(CombatCommand::ChooseOffered(i)));
        }
        Step::Confirm => {
            s.apply(combat(CombatCommand::ConfirmTarget));
        }
        Step::EndTurn => {
            s.apply(combat(CombatCommand::EndTurn));
        }
        Step::Finish => s.finish_fight(),
        Step::Stop => return false,
    }
    // What a screen does after every input.
    s.sync();
    true
}

// ---- as key presses ---------------------------------------------------------------

fn press(app: &mut App, code: KeyCode) {
    app.handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
    // With animations on, the ancient plants their staff before an offer is taken.
    while app.flourish.is_some() {
        app.tick(PLANT_MS);
    }
}

fn digit(n: usize) -> KeyCode {
    KeyCode::Char(if n == 9 {
        '0'
    } else {
        (b'1' + n as u8) as char
    })
}

fn as_keys(app: &mut App, step: Step) -> bool {
    match step {
        Step::Entry(k, _) => {
            let len = app.entries().len();
            if app.picking.is_some() {
                // A grid of cards: it has no number keys.
                match k {
                    0 => press(app, KeyCode::Home),
                    k if k + 1 == len => press(app, KeyCode::End),
                    _ => panic!("a pick the script cannot reach by keys"),
                }
            } else if k < 10 {
                press(app, digit(k));
            } else {
                while app.cursor < k {
                    press(app, KeyCode::Down);
                }
            }
            assert_eq!(app.cursor, k);
            press(app, KeyCode::Enter);
            // The first Enter on a card to upgrade only shows what it becomes.
            if app.pick_preview.is_some() {
                press(app, KeyCode::Enter);
            }
        }
        Step::Node => {
            press(app, digit(0));
            press(app, KeyCode::Enter);
        }
        Step::PlayAt(i) => {
            press(app, digit(i));
            press(app, KeyCode::Enter);
        }
        Step::Offered(i) => press(app, digit(i)),
        Step::Confirm | Step::Finish => press(app, KeyCode::Enter),
        Step::EndTurn => press(app, KeyCode::Char('e')),
        Step::Stop => return false,
    }
    true
}

/// Play `text`'s game both ways.
fn play_both(text: &str, speed: AnimSpeed) -> (Script, Session<CombatSession>, App) {
    let mut s: Session<CombatSession> = Session::new(seed(text));
    s.start_run();
    let mut script = Script::default();
    loop {
        let step = script.next(&s);
        if !as_commands(&mut s, step) {
            break;
        }
    }

    let mut app = App::new(seed(text));
    app.set_anim_speed(speed);
    let mut keys = Script::default();
    loop {
        let step = keys.next(&app.session);
        if !as_keys(&mut app, step) {
            break;
        }
    }
    (script, s, app)
}

fn same_run(text: &str, speed: AnimSpeed) -> HashSet<Screen> {
    let (script, s, app) = play_both(text, speed);
    let by_commands = serde_json::to_string(&s.run).unwrap();
    let by_keys = serde_json::to_string(&app.run).unwrap();
    assert_eq!(
        by_commands, by_keys,
        "{text}: the two games ended differently"
    );
    assert_eq!(s.screen(), app.screen(), "{text}");
    assert_eq!(
        script.moves, MOVES,
        "{text}: the script walked the whole way"
    );
    script.seen
}

fn reached(seen: &HashSet<Screen>, screens: &[Screen]) {
    for screen in screens {
        assert!(seen.contains(screen), "{screen:?} not reached: {seen:?}");
    }
}

// The seeds are picked for what they pass through. (K7QM-X2PA asks for an incense to be
// picked in its first fight, which the script has no keys for.)

#[test]
fn a_game_with_a_shop_and_an_event_is_the_same_by_commands_and_by_keys() {
    let seen = same_run("3JTR-5BWM", AnimSpeed::Off);
    reached(
        &seen,
        &[
            Screen::Ancient,
            Screen::Map,
            Screen::Combat,
            Screen::Rewards,
            Screen::Shop,
            Screen::Event,
        ],
    );
}

#[test]
fn a_game_with_a_rest_site_is_the_same_with_animations_on() {
    let seen = same_run("9ZZZ-1111", AnimSpeed::Normal);
    reached(&seen, &[Screen::Rest, Screen::Shop, Screen::Combat]);
}

#[test]
fn another_game_is_the_same_too() {
    let seen = same_run("4NP5-QR6S", AnimSpeed::Off);
    reached(&seen, &[Screen::Event, Screen::Combat]);
}
