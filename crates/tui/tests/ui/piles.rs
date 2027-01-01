#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, mouse::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- piles, deck, hovers and the options menu --------------------------------

#[test]
pub(crate) fn the_piles_are_spread_out_and_the_deck_is_top_right() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let a = &app.anchors;
    // Draw at the left edge, discard at the right, all on the row between the fight and
    // your hand.
    assert!(a.draw_pile.x < 5, "{:?}", a.draw_pile);
    assert!(a.discard_pile.x > 100, "{:?}", a.discard_pile);
    let end = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::EndTurn)
        .unwrap()
        .rect;
    assert!(end.bottom() <= a.hand_area.y, "{end:?}");
    assert!(end.y >= a.center.bottom(), "{end:?}");
    assert_eq!(end.y, a.discard_pile.y);
    // The deck is in the top bar, near the right edge.
    assert_eq!(a.deck.y, 0);
    assert!(a.deck.x > 120, "{:?}", a.deck);
    let top = render(&mut app).lines().next().unwrap().to_string();
    assert!(
        top.contains(&format!("Deck {}", app.session.run.deck.len())),
        "{top}"
    );
}

pub(crate) fn hover(app: &mut App, hit: Hit) {
    render(app);
    let (x, y) = center_of(app, hit);
    mouse(app, MouseEventKind::Moved, x, y);
}

#[test]
pub(crate) fn resting_the_mouse_on_energy_the_piles_and_end_turn_explains_them() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    for (hit, words) in [
        (Hit::Energy, "Spent to play cards"),
        (Hit::Pile(PileKind::Draw), "Where the cards you draw"),
        (Hit::Pile(PileKind::Discard), "Cards you have played"),
        (Hit::EndTurn, "Ends your turn"),
    ] {
        hover(&mut app, hit);
        assert!(!render(&mut app).contains(words), "not before the pause");
        app.tick(1000);
        let text = render(&mut app);
        assert!(text.contains(words), "{words}\n{text}");
    }
}

#[test]
pub(crate) fn the_aiming_message_is_a_small_window_above_the_enemies() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::MireLeech, EnemyKind::MireLeech]);
    set_hand(&mut app, &[CardId::Cut; 10]);
    app.session.combat.as_mut().unwrap().select(4);
    render(&mut app);
    key(&mut app, KeyCode::Enter); // aim card 4
    let text = render(&mut app);
    let m = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Message)
        .unwrap()
        .rect;
    assert_eq!(m.height, 3, "{m:?}");
    assert!(m.width < W - 40, "not the whole width: {m:?}");
    let rows: Vec<&str> = text.lines().collect();
    assert!(
        rows[m.y as usize + 1].contains("AIMING"),
        "{}",
        rows[m.y as usize + 1]
    );
    // In the stage, above the enemies, and clear of the hand and the controls.
    let stage = app.anchors.center;
    assert!(
        m.y >= stage.y && m.bottom() < stage.y + 6,
        "{m:?} {stage:?}"
    );
    for h in &app.hits {
        if matches!(
            h.hit,
            Hit::Card(_) | Hit::Energy | Hit::EndTurn | Hit::Pile(_)
        ) {
            assert!(!m.intersects(h.rect), "{:?} {m:?}", h.hit);
        }
        // An enemy's panel is tall, with empty room above its (shorter) picture.
        if let Hit::Enemy(_) = h.hit {
            assert!(m.bottom() <= h.rect.y + 8, "{m:?} {:?}", h.rect);
        }
    }
}

#[test]
pub(crate) fn the_discard_message_does_not_sit_under_a_lifted_card() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 10]);
    app.session.combat.as_mut().unwrap().select(5);
    app.session.combat.as_mut().unwrap().combat.phase = Phase::Discarding { count: 2 };
    let text = render(&mut app);
    assert!(
        text.contains("DISCARD") && text.contains("2 cards"),
        "{text}"
    );
    let m = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Message)
        .unwrap()
        .rect;
    let card = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(5))
        .unwrap()
        .rect;
    assert_eq!(card.height, 15);
    assert!(
        card.y >= m.bottom(),
        "the lifted card stays below it: {card:?} {m:?}"
    );
}

#[test]
pub(crate) fn the_keys_are_not_written_on_the_combat_screen() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(
        !text.contains("Enter play") && !text.contains("e end turn"),
        "{text}"
    );
}

#[test]
pub(crate) fn the_settings_menu_lists_the_keys_in_a_fight_and_question_mark_opens_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, '?');
    assert!(app.options.is_some());
    let text = render(&mut app);
    for want in ["Keys", "end your turn", "F1-F3", "select a card"] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    ch(&mut app, '?');
    assert!(app.options.is_none(), "the same key closes it");
    ch(&mut app, 'o');
    assert!(app.options.is_some());
    key(&mut app, KeyCode::Esc);
    assert!(app.options.is_none());
}

#[test]
pub(crate) fn the_top_bar_shows_the_turn_in_a_fight() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let top = render(&mut app).lines().next().unwrap().to_string();
    assert!(top.contains("Turn 1"), "{top}");
}

#[test]
pub(crate) fn resting_the_mouse_on_an_enemy_explains_it_after_a_pause() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let name = app.session.combat.as_ref().unwrap().combat.enemies[0]
        .kind
        .name();
    hover(&mut app, Hit::Enemy(0));
    assert!(!render(&mut app).contains(name), "not yet");
    app.tick(700);
    let text = render(&mut app);
    // The name only shows up here, with its details; not what it will do.
    assert!(text.contains(name) && text.contains("HP "), "{text}");
    assert!(!text.contains("Next:"), "no intent details\n{text}");
    // Moving off dismisses it.
    mouse(&mut app, MouseEventKind::Moved, 1, 38);
    assert!(!render(&mut app).contains(name));
}

#[test]
pub(crate) fn enemies_do_not_explain_themselves_while_aiming() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting]);
    ch(&mut app, '1');
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    hover(&mut app, Hit::Enemy(0));
    app.tick(2000);
    assert!(!render(&mut app).contains("Next:"));
}

#[test]
pub(crate) fn relics_in_the_top_bar_explain_themselves() {
    let mut app = App::new(seed());
    let text = render(&mut app);
    assert!(
        text.contains(gloam_tui::icons::relic(app.session.run.relics[0])),
        "{text}"
    );
    hover(&mut app, Hit::Relic(0));
    assert!(!render(&mut app).contains("draw 2 extra cards"), "not yet");
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Pale Wick"), "{text}");
    assert!(text.contains("draw 2 extra cards"), "{text}");
    mouse(&mut app, MouseEventKind::Moved, 100, 20);
    assert!(!render(&mut app).contains("draw 2 extra cards"));
}

#[test]
pub(crate) fn the_gear_and_o_open_the_options_menu() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    assert!(app.options.is_none());
    click_hit(&mut app, Hit::Options);
    let text = render(&mut app);
    assert!(app.options.is_some());
    assert!(
        text.contains("Options") && text.contains("Tooltip delay"),
        "{text}"
    );
    // The gear (or anywhere else) closes it again.
    click_hit(&mut app, Hit::Options);
    assert!(app.options.is_none());
    ch(&mut app, 'o');
    assert!(app.options.is_some());
    key(&mut app, KeyCode::Esc);
    assert!(app.options.is_none());
    // Esc with nothing to cancel does not open it.
    key(&mut app, KeyCode::Esc);
    assert!(app.options.is_none());
}

#[test]
pub(crate) fn the_options_change_animations_and_tooltip_delay() {
    use gloam_tui::anim::AnimSpeed;
    use gloam_tui::app::TipDelay;
    let mut app = App::new(seed());
    ch(&mut app, 'o');
    assert_eq!(app.anim.speed(), AnimSpeed::Off);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.anim.speed(), AnimSpeed::Fast);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.anim.speed(), AnimSpeed::Off);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.tip_delay, TipDelay::Long);
    let text = render(&mut app);
    assert!(text.contains("Long"), "{text}");
    // Mouse: hovering a row selects it, clicking steps it.
    render(&mut app);
    let (x, y) = center_of(&app, Hit::OptRow(1));
    click(&mut app, x, y);
    assert_eq!(app.tip_delay, TipDelay::Short);
    assert_eq!(app.options, Some(1));
}

#[test]
pub(crate) fn a_longer_tooltip_delay_waits_longer() {
    use gloam_tui::app::TipDelay;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.tip_delay = TipDelay::Long;
    let name = app.session.combat.as_ref().unwrap().combat.enemies[0]
        .kind
        .name();
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    assert!(!render(&mut app).contains(name));
    app.tick(400);
    assert!(render(&mut app).contains(name));
}

#[test]
pub(crate) fn the_options_menu_leads_to_abandoning_and_quitting_through_the_dialog() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'o');
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down); // past Top bar
    key(&mut app, KeyCode::Enter); // Abandon run
    assert!(app.options.is_none() && app.confirm_quit);
    assert_eq!(app.confirm_sel, ConfirmSel::Menu);
    key(&mut app, KeyCode::Esc);
    assert!(!app.confirm_quit && app.session.mode == Mode::Run);
    ch(&mut app, 'o');
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down); // past Top bar
    key(&mut app, KeyCode::Enter); // Quit game
    assert!(app.confirm_quit);
    assert_eq!(app.confirm_sel, ConfirmSel::Yes);
}

#[test]
pub(crate) fn nothing_underneath_reacts_while_the_options_are_open() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Sting]);
    ch(&mut app, 'o');
    let hand = app.session.combat.as_ref().unwrap().combat.hand.len();
    key(&mut app, KeyCode::Char('e'));
    key(&mut app, KeyCode::Char('1'));
    assert_eq!(app.session.combat.as_ref().unwrap().combat.hand.len(), hand);
    assert_eq!(app.session.combat.as_ref().unwrap().combat.turn, 1);
}

#[test]
pub(crate) fn resting_the_mouse_on_you_lists_your_statuses() {
    use gloam_core::status::Status;
    let mut app = App::new(seed());
    into_fight(&mut app);
    hover(&mut app, Hit::Player);
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("No buffs or debuffs"), "{text}");
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(Status::Murk, 2);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(Status::Weak, 1);
    let text = render(&mut app);
    assert!(
        text.contains("Murk 2") && text.contains("Turn end: gain 2 Block"),
        "{text}"
    );
    assert!(
        text.contains("Weak 1") && text.contains("25% less attack damage"),
        "{text}"
    );
    mouse(&mut app, MouseEventKind::Moved, 100, 38);
    assert!(!render(&mut app).contains("Turn end: gain 2 Block"));
}

#[test]
pub(crate) fn a_crowd_of_statuses_wraps_instead_of_being_cut_off() {
    use gloam_core::status::Status::*;
    let mut app = App::new(seed());
    into_fight(&mut app);
    let all = [
        Strength, Dexterity, Weak, Vulnerable, Frail, Poison, Miasma, Murk, Fangs, Spite, Thorns,
        Ritual,
    ];
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        for s in all {
            c.player.statuses.add(s, 2);
            c.enemies[0].statuses.add(s, 2);
        }
    }
    let text = render(&mut app);
    for s in all {
        let glyphs = gloam_tui::icons::status_glyphs(s);
        assert!(
            text.matches(&glyphs).count() >= 2,
            "{s:?} shown on both panels\n{text}"
        );
    }
    assert!(text.contains("▐3/3▌"), "{text}");
    assert!(text.contains("HP 70/70"), "{text}");
}

#[test]
pub(crate) fn energy_shows_the_count_over_the_usual_and_can_exceed_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.player.energy = 2;
    assert!(render(&mut app).contains("▐2/3▌"));
    // Energy from a card: more than the usual.
    app.session.combat.as_mut().unwrap().combat.player.energy = 5;
    assert!(render(&mut app).contains("▐5/3▌"));
    app.session.combat.as_mut().unwrap().combat.player.energy = 3;
    let text = render(&mut app);
    assert!(text.contains("▐3/3▌"), "{text}");
    assert!(!text.contains('●') && !text.contains('○'), "{text}");
}

#[test]
pub(crate) fn a_relic_that_adds_energy_raises_the_second_number() {
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    let c = &mut app.session.combat.as_mut().unwrap().combat;
    c.relics.push(RelicId::ObsidianCrown);
    c.player.energy = 3;
    assert!(render(&mut app).contains("▐3/4▌"));
}
