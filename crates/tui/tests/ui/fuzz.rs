#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, history::*, incense::*, keyboard::*,
    library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- whole runs ---------------------------------------------------------

/// Press whatever keys make progress. Returns false when the run is over.
pub(crate) fn bot_step(app: &mut App) -> bool {
    match app.session.screen() {
        Screen::GameOver
        | Screen::Victory
        | Screen::Title
        | Screen::NewRun
        | Screen::Library
        | Screen::History => {
            return false;
        }
        Screen::Ancient
        | Screen::Map
        | Screen::Rewards
        | Screen::Rest
        | Screen::Event
        | Screen::ActComplete => key(app, KeyCode::Enter),
        Screen::Shop | Screen::QuickPool | Screen::QuickShop => {
            // Walk to the last entry (Leave, or Confirm) and take it.
            for _ in 0..30 {
                key(app, KeyCode::Down);
            }
            key(app, KeyCode::Enter);
        }
        Screen::Combat => {
            let ui = app.session.combat.as_mut().unwrap();
            if ui.combat.phase == Phase::PickingIncense {
                let slot = ui
                    .combat
                    .incense
                    .iter()
                    .position(|i| i.is_some_and(|i| i.reach() != gloam_core::incense::Reach::Ally))
                    .unwrap_or(0);
                ui.pick_incense(slot);
            } else if ui.is_over() || ui.targeting.is_some() || ui.offered().is_some() {
                key(app, KeyCode::Enter);
            } else {
                let discarding = matches!(
                    ui.combat.phase,
                    Phase::Discarding { .. } | Phase::PickingCard { .. }
                );
                let pick = (0..ui.combat.hand.len()).find(|&i| discarding || ui.combat.can_play(i));
                match pick {
                    Some(i) => {
                        ui.select(i);
                        key(app, KeyCode::Enter);
                    }
                    None => ch(app, 'e'),
                }
            }
        }
    }
    true
}

#[test]
pub(crate) fn a_bot_can_play_through_fights_rewards_rests_and_shops() {
    let mut fights_won = 0;
    let mut screens = std::collections::HashSet::new();
    for n in 0..8u64 {
        let mut app = App::new(Seed::from_bits(n));
        let mut before = app.session.screen();
        for step in 0..6000 {
            screens.insert(app.session.screen());
            if step % 40 == 0 {
                render(&mut app);
            }
            if !bot_step(&mut app) {
                break;
            }
            let after = app.session.screen();
            if before != Screen::Rewards && after == Screen::Rewards {
                fights_won += 1;
            }
            before = after;
        }
    }
    assert!(fights_won >= 8, "the bot only won {fights_won} fights");
    for s in [
        Screen::Ancient,
        Screen::Map,
        Screen::Combat,
        Screen::Rewards,
    ] {
        assert!(screens.contains(&s), "never saw {s:?}");
    }
}

#[test]
pub(crate) fn every_screen_renders_at_the_minimum_size() {
    // Run several seeds far enough to see every kind of screen and render
    // each one at exactly 150x40.
    let mut seen = std::collections::HashSet::new();
    for n in 0..16u64 {
        let mut app = App::new(Seed::from_bits(n));
        for step in 0..4000 {
            seen.insert(app.session.screen());
            if step % 8 == 0 {
                render(&mut app);
            }
            if !bot_step(&mut app) {
                seen.insert(app.session.screen());
                render(&mut app);
                break;
            }
        }
    }
    for s in [
        Screen::GameOver,
        Screen::Combat,
        Screen::Ancient,
        Screen::Rewards,
        Screen::Map,
    ] {
        assert!(seen.contains(&s), "never reached {s:?}");
    }
}

#[test]
pub(crate) fn losing_shows_the_game_over_screen_with_the_seed() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.player.hp = 1;
    // End turns until the enemies kill us.
    for _ in 0..50 {
        if app.session.combat.as_ref().is_none_or(|c| c.is_over()) {
            break;
        }
        ch(&mut app, 'e');
    }
    let text = render(&mut app);
    assert!(text.contains("DEFEATED"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::GameOver);
    let text = render(&mut app);
    assert!(text.contains("Your run ends"), "{text}");
    assert!(text.contains("K7QM-X2PA"));
    key(&mut app, KeyCode::Down); // past "Main menu"
    key(&mut app, KeyCode::Enter);
    assert!(app.session.quit);
}

// ---- fuzz ---------------------------------------------------------------

pub(crate) struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

pub(crate) fn random_event(rng: &mut Rng) -> Event {
    let codes = [
        KeyCode::Enter,
        KeyCode::Esc,
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Tab,
        KeyCode::Backspace,
        KeyCode::Char(' '),
        KeyCode::Char('e'),
        KeyCode::Char('d'),
        KeyCode::Char('h'),
        KeyCode::Char('j'),
        KeyCode::Char('k'),
        KeyCode::Char('l'),
        KeyCode::Char('1'),
        KeyCode::Char('5'),
        KeyCode::Char('9'),
        KeyCode::Char('0'),
        KeyCode::Char('x'),
    ];
    match rng.below(4) {
        0 | 1 => Event::Key(KeyEvent::new(
            codes[rng.below(codes.len() as u64) as usize],
            KeyModifiers::NONE,
        )),
        2 => {
            let kind = match rng.below(5) {
                0 => MouseEventKind::Down(MouseButton::Left),
                1 => MouseEventKind::Down(MouseButton::Right),
                2 => MouseEventKind::Moved,
                3 => MouseEventKind::ScrollUp,
                _ => MouseEventKind::ScrollDown,
            };
            Event::Mouse(MouseEvent {
                kind,
                column: rng.below(W as u64 + 10) as u16,
                row: rng.below(H as u64 + 10) as u16,
                modifiers: KeyModifiers::NONE,
            })
        }
        _ => Event::Resize(W, H),
    }
}

#[test]
pub(crate) fn random_input_never_panics() {
    for n in 0..6u64 {
        let mut app = App::new(Seed::from_bits(n * 7919));
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ (n + 1));
        for step in 0..1500 {
            // Never let `q` end the run early; the fuzz keys avoid it, but a
            // quit flag would make the rest meaningless.
            assert!(!app.session.quit);
            render(&mut app);
            let ev = random_event(&mut rng);
            app.handle_event(&ev);
            if app.session.screen() == Screen::GameOver && step > 100 {
                // Restart so fuzzing keeps exercising live screens.
                app = App::new(Seed::from_bits(n * 7919 + step));
            }
        }
    }
}

#[test]
pub(crate) fn rendering_odd_sizes_never_panics() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    for (w, h) in [
        (0, 0),
        (1, 1),
        (10, 3),
        (149, 39),
        (150, 39),
        (151, 41),
        (300, 80),
    ] {
        render_at(&mut app, w, h);
    }
}
