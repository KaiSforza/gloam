#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- keyboard -----------------------------------------------------------

#[test]
pub(crate) fn keyboard_plays_a_whole_fight_turn() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let start_hand = app.session.combat.as_ref().unwrap().combat.hand.len();
    // Move right, then back left: stays in range.
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Left);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 0);
    ch(&mut app, '3');
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 2);
    ch(&mut app, '9'); // past the end of a 7-card hand clamps
    assert_eq!(
        app.session.combat.as_ref().unwrap().selected,
        start_hand - 1
    );

    ch(&mut app, '1');
    let first = app.session.combat.as_ref().unwrap().combat.hand[0].id;
    key(&mut app, KeyCode::Enter);
    // Attacks may need a target when several enemies are alive.
    if app.session.combat.as_ref().unwrap().targeting.is_some() {
        key(&mut app, KeyCode::Right);
        key(&mut app, KeyCode::Enter);
    }
    let ui = app.session.combat.as_ref().unwrap();
    assert!(
        ui.combat.hand.len() < start_hand || ui.combat.player.energy < 3,
        "playing {first:?} should have an effect"
    );
    // Cards like Fade ask for a discard; answer it before ending the turn.
    while matches!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::Discarding { .. }
    ) {
        key(&mut app, KeyCode::Enter);
    }
    ch(&mut app, 'e');
    assert_eq!(app.session.combat.as_ref().unwrap().combat.turn, 2);
}

#[test]
pub(crate) fn keys_held_with_ctrl_or_alt_are_not_the_games() {
    for mods in [
        KeyModifiers::CONTROL,
        KeyModifiers::ALT,
        KeyModifiers::CONTROL | KeyModifiers::ALT,
    ] {
        let mut app = App::new(seed());
        into_fight(&mut app);
        let turn = app.session.combat.as_ref().unwrap().combat.turn;
        let hand = app.session.combat.as_ref().unwrap().combat.hand.len();
        let energy = app.session.combat.as_ref().unwrap().combat.player.energy;
        for code in [KeyCode::Char('e'), KeyCode::Enter, KeyCode::Char('1')] {
            app.handle_event(&Event::Key(KeyEvent::new(code, mods)));
        }
        let ui = app.session.combat.as_ref().unwrap();
        assert_eq!(ui.combat.turn, turn, "{mods:?} ended the turn");
        assert_eq!(ui.combat.hand.len(), hand, "{mods:?} played a card");
        assert_eq!(ui.combat.player.energy, energy);
        assert_eq!(ui.selected, 0, "{mods:?} moved the cursor");
    }
}

#[test]
pub(crate) fn escape_cancels_targeting() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    // Find an attack and make sure there are multiple enemies.
    let ui = app.session.combat.as_mut().unwrap();
    if ui.combat.enemies.len() < 2 {
        return;
    }
    let idx = ui
        .combat
        .hand
        .iter()
        .position(|c| c.id == gloam_core::card::CardId::Cut);
    let Some(idx) = idx else { return };
    ui.select(idx);
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    let text = render(&mut app);
    assert!(text.contains("Choose a target"), "{text}");
    key(&mut app, KeyCode::Esc);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_none());
}

pub(crate) fn ctrl_c(app: &mut App) {
    app.handle_event(&Event::Key(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    )));
}

#[test]
pub(crate) fn q_asks_before_quitting() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    assert!(!app.session.quit, "q only asks");
    assert!(app.confirm_quit);
    let text = render(&mut app);
    assert!(text.contains("Leave Gloam?"), "{text}");
    assert!(
        text.contains("Your run is saved (seed K7QM-X2PA)"),
        "{text}"
    );
    assert!(
        text.contains("Yes (y)") && text.contains("No (n)"),
        "{text}"
    );
}

// ---- a build that cannot quit (the browser) ----

pub(crate) fn no_quit_menu_app() -> App {
    let mut app = menu_app();
    app.set_can_quit(false);
    app
}

#[test]
pub(crate) fn without_quit_the_title_offers_none_and_q_does_nothing() {
    let mut app = no_quit_menu_app();
    let text = render(&mut app);
    assert!(text.contains("Settings"), "{text}");
    assert!(!text.contains("Quit") && !text.contains("quit"), "{text}");
    ch(&mut app, 'q');
    ctrl_c(&mut app);
    assert!(!app.session.quit);
    // The Quit row is gone, so no choice index quits.
    for i in 0..8 {
        let mut app = no_quit_menu_app();
        render(&mut app);
        if app.hits.iter().any(|h| h.hit == Hit::Choice(i)) {
            click_hit(&mut app, Hit::Choice(i));
        }
        assert!(!app.session.quit, "choice {i}");
    }
}

#[test]
pub(crate) fn without_quit_a_run_has_only_the_menu_in_the_dialog_options_and_hints() {
    let mut app = App::new(seed());
    app.set_can_quit(false);
    into_fight(&mut app);
    // q opens the same dialog, with only the menu and stay.
    ch(&mut app, 'q');
    assert!(app.confirm_quit && !app.session.quit);
    let text = render(&mut app);
    assert!(
        text.contains("Menu (m)") && text.contains("No (n)"),
        "{text}"
    );
    assert!(
        !text.contains("Yes (y)") && !text.contains("Leave Gloam"),
        "{text}"
    );
    ch(&mut app, 'y');
    assert!(app.confirm_quit && !app.session.quit, "y is nothing");
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.confirm_sel, ConfirmSel::Menu, "two buttons to cycle");
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.confirm_sel, ConfirmSel::No);
    key(&mut app, KeyCode::Esc);
    assert!(!app.confirm_quit);
    // The options menu ends at Main menu, and q there asks the same.
    ch(&mut app, 'o');
    let text = render(&mut app);
    assert!(text.contains("Main menu"), "{text}");
    assert!(!text.contains("Quit") && !text.contains("quit"), "{text}");
    for _ in 0..8 {
        key(&mut app, KeyCode::Down);
    }
    key(&mut app, KeyCode::Enter);
    assert!(app.confirm_quit && app.confirm_sel == ConfirmSel::Menu);
    assert!(!app.session.quit);
    // Menu goes to the main menu.
    ch(&mut app, 'm');
    assert!(app.session.mode == Mode::Menu && !app.session.quit);
}

#[test]
pub(crate) fn with_quit_the_dialog_options_and_hints_are_unchanged() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'o');
    let text = render(&mut app);
    assert!(
        text.contains("Quit game") && text.contains("quit"),
        "{text}"
    );
}

#[test]
pub(crate) fn y_confirms_the_quit() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    ch(&mut app, 'y');
    assert!(app.session.quit);
}

#[test]
pub(crate) fn n_and_escape_cancel_the_quit() {
    for cancel in [KeyCode::Char('n'), KeyCode::Esc] {
        let mut app = App::new(seed());
        ch(&mut app, 'q');
        key(&mut app, cancel);
        assert!(!app.session.quit && !app.confirm_quit, "{cancel:?}");
        // And the game carries on.
        take_first_boon(&mut app);
        assert_eq!(app.session.screen(), Screen::Map);
    }
}

#[test]
pub(crate) fn enter_picks_the_highlighted_button_which_starts_on_no() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    assert_eq!(
        app.confirm_sel,
        ConfirmSel::No,
        "the safe choice is the default"
    );
    key(&mut app, KeyCode::Enter);
    assert!(!app.session.quit && !app.confirm_quit);

    ch(&mut app, 'q');
    key(&mut app, KeyCode::Left); // Menu
    assert_eq!(app.confirm_sel, ConfirmSel::Menu);
    key(&mut app, KeyCode::Left); // Yes
    assert_eq!(app.confirm_sel, ConfirmSel::Yes);
    key(&mut app, KeyCode::Enter);
    assert!(app.session.quit);
}

#[test]
pub(crate) fn ctrl_c_asks_and_a_second_ctrl_c_confirms() {
    let mut app = App::new(seed());
    ctrl_c(&mut app);
    assert!(!app.session.quit && app.confirm_quit);
    ctrl_c(&mut app);
    assert!(app.session.quit);
}

#[test]
pub(crate) fn nothing_else_reacts_while_the_dialog_is_open() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    for c in ['d', 'e', '1', 'j', 'k', 'x'] {
        ch(&mut app, c);
    }
    key(&mut app, KeyCode::Down);
    assert_eq!(
        app.session.screen(),
        Screen::Ancient,
        "the ancient is still waiting"
    );
    assert_eq!(app.session.ui.viewer.open, None);
    assert!(app.confirm_quit && !app.session.quit);
}

#[test]
pub(crate) fn the_quit_dialog_works_with_the_mouse() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    render(&mut app);
    let (x, y) = center_of(&app, Hit::ConfirmNo);
    click(&mut app, x, y);
    assert!(!app.confirm_quit && !app.session.quit);

    ch(&mut app, 'q');
    render(&mut app);
    let (x, y) = center_of(&app, Hit::ConfirmYes);
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(
        app.confirm_sel,
        ConfirmSel::Yes,
        "hover highlights the button"
    );
    click(&mut app, x, y);
    assert!(app.session.quit);
}

#[test]
pub(crate) fn clicking_outside_the_dialog_cancels_it_without_acting() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    ch(&mut app, 'q');
    render(&mut app);
    // Click right on a map node: the click only dismisses the dialog and
    // must not also walk onto the node.
    let (x, y) = center_of(&app, Hit::Node(0));
    click(&mut app, x, y);
    assert!(!app.confirm_quit);
    assert_eq!(app.session.screen(), Screen::Map);
    assert_eq!(app.session.run.position, None);
}

#[test]
pub(crate) fn the_dialog_shows_even_on_a_tiny_terminal() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    let text = render_at(&mut app, 60, 12);
    // The dialog sits on top of the "too small" notice.
    assert!(text.contains("Leave Gloam?"), "{text}");
    assert!(app.confirm_quit);
    ch(&mut app, 'y');
    assert!(app.session.quit, "you can always get out");
}

#[test]
pub(crate) fn the_game_over_quit_entry_needs_no_confirmation() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.phase = Phase::Lost;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::GameOver);
    key(&mut app, KeyCode::Down); // "Main menu" comes first
    key(&mut app, KeyCode::Enter);
    assert!(app.session.quit);
}

#[test]
pub(crate) fn the_deck_overlay_opens_and_closes() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    ch(&mut app, 'd');
    assert_eq!(app.session.ui.viewer.open, Some(Overlay::Deck));
    let text = render(&mut app);
    let title = format!("Your deck ({})", app.session.run.deck.len());
    assert!(text.contains(&title), "{title} missing\n{text}");
    // Cards, not lines, and every one of them: five Cuts are five cards.
    assert!(text.contains("Shroud"), "{text}");
    assert!(text.matches("Cut").count() >= 5, "{text}");
    assert!(!text.contains('×'), "no counts, just the cards\n{text}");
    // Other keys are ignored while it is open.
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.ui.viewer.open, None);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
pub(crate) fn combat_overlay_shows_the_piles() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'p');
    assert_eq!(app.session.ui.viewer.open, Some(Overlay::Piles));
    let text = render(&mut app);
    assert!(text.contains("Draw pile"), "{text}");
    assert!(text.contains("Discard pile"));
    assert!(text.contains("Exhausted"));
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.ui.viewer.open, None);
}

#[test]
pub(crate) fn map_keys_choose_and_enter_a_node() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    let n = app.session.available_nodes().len();
    key(&mut app, KeyCode::Right);
    assert_eq!(app.cursor, 1.min(n - 1));
    key(&mut app, KeyCode::Left);
    assert_eq!(app.cursor, 0);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.cursor, 0, "cursor stops at the edge");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Combat);
}
