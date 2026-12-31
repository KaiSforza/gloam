#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, mouse::*, piles::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- Pin ---------------------------------------------------------------------

/// A fight where these cards are in hand and Pin keeps `pin` of them.
pub(crate) fn pin_fight(cards: &[CardId], pin: i32) -> App {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, cards);
    let c = &mut app.session.combat.as_mut().unwrap().combat;
    c.player.statuses.add(gloam_core::status::Status::Pin, pin);
    for e in &mut c.enemies {
        e.hp = 200;
        e.max_hp = 200;
        e.intent = gloam_core::enemy::bog_wisp::FLICKER;
    }
    app
}

pub(crate) fn pin_phase(app: &App) -> Phase {
    app.session.combat.as_ref().unwrap().combat.phase
}

pub(crate) fn pin_kept(app: &App) -> Vec<u32> {
    app.session.combat.as_ref().unwrap().combat.kept.clone()
}

#[test]
pub(crate) fn pin_end_turn_asks_what_to_keep_with_a_hint_and_a_done_button() {
    let mut app = pin_fight(&[CardId::Cut, CardId::Shroud, CardId::Cut], 2);
    let before = render(&mut app);
    assert!(
        before.contains("End Turn") && !before.contains("Done"),
        "{before}"
    );
    ch(&mut app, 'e');
    assert_eq!(pin_phase(&app), Phase::Keeping { max: 2 });
    let text = render(&mut app);
    assert!(text.contains("KEEP"), "{text}");
    assert!(text.contains("up to 2 cards to keep"), "{text}");
    assert!(text.contains("0 of 2 chosen"), "{text}");
    assert!(text.contains("Enter marks or unmarks"), "{text}");
    assert!(
        text.contains("Done") && !text.contains("End Turn"),
        "{text}"
    );
    // Nothing has left the hand yet.
    assert_eq!(app.session.combat.as_ref().unwrap().combat.hand.len(), 3);
}

#[test]
pub(crate) fn pin_keys_mark_unmark_and_finish() {
    let mut app = pin_fight(&[CardId::Cut, CardId::Shroud, CardId::Cut], 1);
    ch(&mut app, 'e');
    let pin = gloam_tui::icons::status_glyphs(gloam_core::status::Status::Pin);
    let drawn = |text: &str| text.matches(pin.as_str()).count();
    let unmarked = drawn(&render(&mut app));
    app.session.combat.as_mut().unwrap().select(1);
    key(&mut app, KeyCode::Enter);
    assert_eq!(pin_kept(&app).len(), 1);
    let marked = render(&mut app);
    assert_eq!(drawn(&marked), unmarked + 1, "a pin on the card\n{marked}");
    assert!(marked.contains("1 of 1 chosen"), "{marked}");
    assert!(marked.contains(&pin), "the pin mark is drawn: {marked}");
    // Enter again takes the mark off; another card can then be marked.
    key(&mut app, KeyCode::Enter);
    assert!(pin_kept(&app).is_empty());
    key(&mut app, KeyCode::Left);
    key(&mut app, KeyCode::Enter);
    // A second one is refused with a line in the log, and nothing changes.
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Enter);
    assert_eq!(pin_kept(&app).len(), 1);
    assert!(
        app.session
            .combat
            .as_ref()
            .unwrap()
            .log
            .last()
            .unwrap()
            .starts_with("! ")
    );
    // Esc and the space bar of other modes do nothing here; e finishes.
    key(&mut app, KeyCode::Esc);
    assert_eq!(pin_phase(&app), Phase::Keeping { max: 1 });
    let uid = pin_kept(&app)[0];
    ch(&mut app, 'e');
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!((ui.combat.phase, ui.combat.turn), (Phase::PlayerTurn, 2));
    assert!(
        ui.combat.hand.iter().any(|c| c.uid == uid),
        "the kept card stayed"
    );
    assert_eq!(
        pin_kept(&app),
        vec![uid],
        "it stays marked in the next turn"
    );
    let text = render(&mut app);
    assert!(text.contains(&pin), "{text}");
    assert!(text.contains("End Turn"), "{text}");
}

#[test]
pub(crate) fn pin_mouse_marks_cards_and_the_done_button_finishes() {
    let mut app = pin_fight(&[CardId::Cut, CardId::Shroud, CardId::Cut], 2);
    render(&mut app);
    click_hit(&mut app, Hit::EndTurn);
    assert_eq!(pin_phase(&app), Phase::Keeping { max: 2 });
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    render(&mut app);
    click_hit(&mut app, Hit::Card(2));
    assert_eq!(pin_kept(&app).len(), 2);
    // Done keeps the two and ends the turn.
    render(&mut app);
    click_hit(&mut app, Hit::EndTurn);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!((ui.combat.phase, ui.combat.turn), (Phase::PlayerTurn, 2));
    let kept = ui.combat.kept.clone();
    assert_eq!(kept.len(), 2);
    assert!(
        kept.iter()
            .all(|u| ui.combat.hand.iter().any(|c| c.uid == *u))
    );
    assert!(
        ui.combat
            .hand
            .iter()
            .all(|c| c.id != CardId::Shroud || !kept.contains(&c.uid))
    );
}

#[test]
pub(crate) fn pin_a_clean_finish_keeps_nothing_and_an_empty_hand_is_not_asked() {
    let mut app = pin_fight(&[CardId::Cut, CardId::Cut], 3);
    ch(&mut app, 'e');
    ch(&mut app, 'e');
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!((ui.combat.phase, ui.combat.turn), (Phase::PlayerTurn, 2));
    assert!(ui.combat.kept.is_empty());
    // The new hand is full of drawn cards; empty it, and the turn ends without a question.
    app.session.combat.as_mut().unwrap().combat.hand.clear();
    ch(&mut app, 'e');
    assert_eq!(pin_phase(&app), Phase::PlayerTurn);
    assert_eq!(app.session.combat.as_ref().unwrap().combat.turn, 3);
}

#[test]
pub(crate) fn pin_is_drawn_among_the_statuses_and_explained_in_the_library_words() {
    let mut app = pin_fight(&[CardId::Cut], 2);
    let text = render(&mut app);
    let pin = gloam_tui::icons::status_glyphs(gloam_core::status::Status::Pin);
    assert!(text.contains(&pin), "{text}");
    assert!(
        gloam_core::status::Status::Pin
            .describe(2)
            .contains("up to 2 cards")
    );
}
