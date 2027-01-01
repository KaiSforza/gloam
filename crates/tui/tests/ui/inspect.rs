#[allow(unused_imports)]
use crate::{common::*, previews::*, tooltips::*};

// ---- inspecting from the keyboard ------------------------------------------------

fn rat_fight() -> App {
    use gloam_core::enemy::EnemyKind;
    use gloam_core::status::Status;
    let mut app = fight_against(&[EnemyKind::GutterRat]);
    app.session.combat.as_mut().unwrap().combat.enemies[0]
        .statuses
        .add(Status::Vulnerable, 2);
    render(&mut app);
    app
}

#[test]
pub(crate) fn i_reaches_an_enemy_its_intent_and_its_statuses_with_no_mouse() {
    let mut app = rat_fight();
    let plain = render(&mut app);
    assert!(!plain.contains("50% more attack damage"), "{plain}");
    ch(&mut app, 'i'); // you
    let text = render(&mut app);
    assert!(text.contains("No buffs or debuffs"), "{text}");
    key(&mut app, KeyCode::Tab); // the enemy
    let text = render(&mut app);
    let sentence = {
        let c = &app.session.combat.as_ref().unwrap().combat;
        gloam_middle::text::intent_sentence(c, 0, c.enemies[0].intent)
    };
    let start = sentence
        .split_whitespace()
        .take(2)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(text.contains("Vulnerable 2"), "{text}");
    assert!(text.contains("50% more attack damage"), "{text}");
    assert!(text.contains(&start), "{start:?} missing\n{text}");
    // No time has passed: it shows at once.
    assert_eq!(app.clock, 0);
}

#[test]
pub(crate) fn tab_wraps_and_left_goes_back() {
    let mut app = rat_fight();
    ch(&mut app, 'i');
    assert_eq!(app.inspect, Some(gloam_tui::app::HoverTarget::Player));
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.inspect, Some(gloam_tui::app::HoverTarget::Enemy(0)));
    key(&mut app, KeyCode::Left);
    assert_eq!(app.inspect, Some(gloam_tui::app::HoverTarget::Player));
    key(&mut app, KeyCode::Left);
    // The last thing: a relic, or the enemy when there is none.
    let last = app.inspect;
    assert_ne!(last, Some(gloam_tui::app::HoverTarget::Player));
    key(&mut app, KeyCode::Right);
    assert_eq!(app.inspect, Some(gloam_tui::app::HoverTarget::Player));
}

#[test]
pub(crate) fn relics_are_inspected_too() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let relics = app.session.run.relics.len();
    assert!(relics > 0);
    ch(&mut app, 'i');
    key(&mut app, KeyCode::Right); // the first enemy
    let enemies = app
        .session
        .combat
        .as_ref()
        .unwrap()
        .combat
        .enemies
        .iter()
        .filter(|e| e.is_alive())
        .count();
    for _ in 1..enemies {
        key(&mut app, KeyCode::Right);
    }
    key(&mut app, KeyCode::Right);
    assert_eq!(app.inspect, Some(gloam_tui::app::HoverTarget::Relic(0)));
    let text = render(&mut app);
    let name = app.session.run.relics[0].name();
    assert!(text.contains(name), "{text}");
}

#[test]
pub(crate) fn esc_leaves_and_the_tooltip_goes() {
    let mut app = rat_fight();
    ch(&mut app, 'i');
    key(&mut app, KeyCode::Tab);
    assert!(render(&mut app).contains("Vulnerable 2"));
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.inspect, None);
    assert!(!render(&mut app).contains("Vulnerable 2"));
}

#[test]
pub(crate) fn no_card_is_played_while_inspecting() {
    let mut app = rat_fight();
    set_hand(&mut app, &[CardId::Cut, CardId::Cut]);
    let before = app.session.combat.as_ref().unwrap().combat.hand.len();
    let energy = app.session.combat.as_ref().unwrap().combat.player.energy;
    ch(&mut app, 'i');
    for code in [
        KeyCode::Enter,
        KeyCode::Char(' '),
        KeyCode::Char('1'),
        KeyCode::Char('e'),
        KeyCode::Char('q'),
        KeyCode::Char('d'),
    ] {
        key(&mut app, code);
    }
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert_eq!(c.hand.len(), before);
    assert_eq!(c.player.energy, energy);
    assert_eq!(c.turn, 1);
    assert!(!app.confirm_quit);
    assert!(app.inspect.is_some());
    key(&mut app, KeyCode::Esc);
    // Now the keys play again.
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert!(c.hand.len() < before);
}

#[test]
pub(crate) fn inspecting_is_view_only_and_outside_a_fight_i_is_unchanged() {
    let mut app = rat_fight();
    ch(&mut app, 'x'); // settle what the setup changed
    let _ = app.session.take_effects();
    ch(&mut app, 'i');
    key(&mut app, KeyCode::Tab);
    key(&mut app, KeyCode::Esc);
    assert!(app.session.take_effects().is_empty(), "no save was queued");
    // On the map `i` does nothing, as before.
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    app.tick(view::PLANT_MS);
    app.session.run.rewards = None;
    app.session.run.innate_pending = 0;
    app.session.picking = None;
    assert_eq!(app.session.screen(), Screen::Map);
    let cursor = app.cursor;
    ch(&mut app, 'i');
    assert_eq!(app.inspect, None);
    assert_eq!(app.cursor, cursor);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn a_click_ends_inspecting() {
    let mut app = rat_fight();
    ch(&mut app, 'i');
    click(&mut app, 0, 0);
    assert_eq!(app.inspect, None);
}
