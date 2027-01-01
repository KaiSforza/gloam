#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, fuzz::*, history::*, incense::*, keyboard::*,
    library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

/// A main menu that has a run to continue.
pub(crate) fn menu_with_saved_run() -> App {
    use gloam_middle::session::SaveOp;
    let mut a = App::new(seed());
    into_fight(&mut a);
    let saved = match a.session.take_pending_save() {
        Some(SaveOp::Write(s)) => *s,
        other => panic!("{other:?}"),
    };
    let mut b = App::main_menu(Seed::from_bits(99));
    b.session.resume = Some(saved);
    b
}

#[test]
pub(crate) fn starting_a_new_run_over_a_saved_one_asks_first() {
    let mut app = menu_with_saved_run();
    key(&mut app, KeyCode::Down); // Start new run
    key(&mut app, KeyCode::Enter);
    assert!(app.session.ui.confirm_new);
    assert_eq!(app.session.mode, Mode::Menu, "nothing happens yet");
    let text = render(&mut app);
    assert!(text.contains("Are you sure"), "{text}");
    assert!(text.contains("will be lost"), "{text}");
    assert_eq!(app.confirm_sel, ConfirmSel::No, "starts on the safe answer");
    // Enter on the default, Esc and n all keep the run.
    for cancel in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('n')] {
        key(&mut app, cancel);
        assert!(
            !app.session.ui.confirm_new
                && app.session.mode == Mode::Menu
                && app.session.resume.is_some()
        );
        key(&mut app, KeyCode::Enter);
        assert!(app.session.ui.confirm_new, "{cancel:?}");
    }
    // Other keys do nothing while asking, not even quit.
    ch(&mut app, 'x');
    key(&mut app, KeyCode::Down);
    assert!(app.session.ui.confirm_new && !app.session.quit);
    ch(&mut app, 'y');
    assert!(!app.session.ui.confirm_new);
    assert_eq!(app.session.mode, Mode::NewRun);
    assert!(
        app.session.resume.is_some(),
        "the save is only replaced when the run begins"
    );
}

#[test]
pub(crate) fn the_new_run_question_can_be_answered_with_the_arrows_or_the_mouse() {
    let mut app = menu_with_saved_run();
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.confirm_sel, ConfirmSel::Yes);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.mode, Mode::NewRun);

    let mut app = menu_with_saved_run();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(1));
    assert!(app.session.ui.confirm_new);
    render(&mut app);
    click_hit(&mut app, Hit::ConfirmNo);
    assert!(!app.session.ui.confirm_new && app.session.mode == Mode::Menu);
    click_hit(&mut app, Hit::Choice(1));
    render(&mut app);
    // Clicking away is a no.
    click(&mut app, 2, 2);
    assert!(!app.session.ui.confirm_new && app.session.mode == Mode::Menu);
    click_hit(&mut app, Hit::Choice(1));
    render(&mut app);
    click_hit(&mut app, Hit::ConfirmYes);
    assert_eq!(app.session.mode, Mode::NewRun);
}

#[test]
pub(crate) fn continuing_and_a_first_run_ask_nothing() {
    let mut app = menu_with_saved_run();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Combat);
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    assert!(!app.session.ui.confirm_new);
    assert_eq!(app.session.mode, Mode::NewRun);
}

#[test]
pub(crate) fn settings_open_from_the_menu_with_the_mouse() {
    let mut app = menu_app();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(4));
    assert!(app.options.is_some());
    render(&mut app);
    click_hit(&mut app, Hit::OptRow(0));
    assert_eq!(app.anim.speed(), AnimSpeed::Fast);
    // Only the five settings are rows.
    assert_eq!(app.option_rows(), 5);
    click(&mut app, 2, 2);
    assert!(app.options.is_none());
}

#[test]
pub(crate) fn every_enemy_is_drawn_in_several_colours_with_glowing_eyes() {
    use gloam_core::enemy::EnemyKind;
    use gloam_tui::widgets::{Tone, enemy_art, enemy_lines, enemy_palette};
    use ratatui::style::Modifier;
    for kind in EnemyKind::ALL {
        let lines = enemy_lines(enemy_art(kind), kind, Tone::Normal);
        let colours: std::collections::HashSet<String> = lines
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| format!("{:?}", s.style.fg)))
            .collect();
        assert!(colours.len() >= 3, "{kind:?}: {colours:?}");
        let eye = enemy_palette(kind).eye;
        let eyes: Vec<_> = lines
            .iter()
            .flat_map(|l| l.spans.iter())
            .filter(|s| s.content.contains('◉'))
            .collect();
        assert!(!eyes.is_empty(), "{kind:?} has no eyes");
        for e in eyes {
            assert_eq!(e.style.fg, Some(eye), "{kind:?}");
            assert!(e.style.add_modifier.contains(Modifier::BOLD));
        }
        // A hit flashes the whole thing one colour; being aimed at lightens it.
        let flat: std::collections::HashSet<String> =
            enemy_lines(enemy_art(kind), kind, Tone::Flash(Color::Rgb(255, 0, 0)))
                .iter()
                .flat_map(|l| l.spans.iter().map(|s| format!("{:?}", s.style.fg)))
                .collect();
        assert_eq!(flat.len(), 1, "{kind:?}");
        let lit: std::collections::HashSet<String> =
            enemy_lines(enemy_art(kind), kind, Tone::Bright)
                .iter()
                .flat_map(|l| l.spans.iter().map(|s| format!("{:?}", s.style.fg)))
                .collect();
        assert!(
            lit.is_disjoint(&colours),
            "{kind:?}: aimed-at looks the same"
        );
    }
}

#[test]
pub(crate) fn enemies_differ_from_each_other_in_colour() {
    use gloam_core::enemy::EnemyKind;
    use gloam_tui::widgets::enemy_palette;
    let looks: std::collections::HashSet<String> = EnemyKind::ALL
        .iter()
        .map(|k| format!("{:?}", enemy_palette(*k).outline))
        .collect();
    assert!(looks.len() >= EnemyKind::ALL.len() - 1, "{looks:?}");
}

#[test]
pub(crate) fn the_relic_list_filters_by_rarity_and_ancient() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '2');
    let text = render(&mut app);
    assert!(
        text.contains("Rarity") && text.contains("Belongs to") && text.contains("Offered by"),
        "{text}"
    );
    assert!(text.contains("[ ] Ancient"), "{text}");
    // Ancient relics only.
    press_filter(&mut app, 0, 4);
    assert_eq!(app.library_len(), 32);
    let text = render(&mut app);
    assert!(text.contains("[✓] Ancient"), "{text}");
    assert!(!text.contains("Pale Wick"), "{text}");
    // Sethe's own relics.
    press_filter(&mut app, 2, 1);
    assert_eq!(app.library_len(), 12);
    let text = render(&mut app);
    assert!(
        text.contains("Blood Ledger") && !text.contains("Oil Purse"),
        "{text}"
    );
    assert!(
        text.contains("Only Sethe, Gravewarden offers this"),
        "{text}"
    );
    // The Keeper's relics only.
    ch(&mut app, 'c');
    press_filter(&mut app, 1, 1);
    let text = render(&mut app);
    assert!(text.contains("[✓] The Keeper"), "{text}");
    assert!(
        text.contains("Soot Lens") && !text.contains("Pale Wick"),
        "{text}"
    );
    // Something that matches nothing says so: Orrin offers no rares.
    ch(&mut app, 'c');
    press_filter(&mut app, 0, 3);
    press_filter(&mut app, 2, 0);
    let text = render(&mut app);
    assert!(text.contains("No relic matches"), "{text}");
}

#[test]
pub(crate) fn a_box_can_also_keep_things_out() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '2');
    let all = app.library_len();
    // Starter relics: in, then out, then off again.
    press_filter(&mut app, 0, 0);
    let only = app.library_len();
    press_filter(&mut app, 0, 0);
    let text = render(&mut app);
    assert!(text.contains("[✗] Starter"), "{text}");
    assert_eq!(app.library_len(), all - only);
    press_filter(&mut app, 0, 0);
    assert_eq!(app.library_len(), all, "off again");
}

#[test]
pub(crate) fn the_filter_column_works_with_the_mouse() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    let all = app.library_len();
    render(&mut app);
    // The sixth item is the first Type box (five sort buttons come first).
    let (x, y) = center_of(&app, Hit::LibFilter(5));
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), x, y);
    assert_eq!(
        app.session.ui.library.focus,
        gloam_tui::app::LibFocus::Filters
    );
    assert!(app.library_len() < all, "the box was ticked");
    let text = render(&mut app);
    assert!(text.contains("[✓]"), "{text}");
    // Clicking a card hands the keys back to the list.
    let (cx, cy) = center_of(&app, Hit::LibItem(0));
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), cx, cy);
    assert_eq!(app.session.ui.library.focus, gloam_tui::app::LibFocus::List);
    // Pointing at a box lights it but does not take the keys from the list.
    render(&mut app);
    let (fx, fy) = center_of(&app, Hit::LibFilter(2));
    mouse(&mut app, MouseEventKind::Moved, fx, fy);
    assert_eq!(app.session.ui.library.focus, gloam_tui::app::LibFocus::List);
    assert_eq!(app.session.ui.library.filter_cursor, 2);
}

#[test]
pub(crate) fn the_keys_move_between_the_list_and_the_filter_column() {
    use gloam_tui::app::LibFocus;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    // Left from the first card goes to the filters; right comes back.
    key(&mut app, KeyCode::Left);
    assert_eq!(app.session.ui.library.focus, LibFocus::Filters);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    assert_eq!(app.session.ui.library.filter_cursor, 2);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.session.ui.library.focus, LibFocus::List);
    // From a card further in, left moves along the row.
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.session.ui.library.focus, LibFocus::List);
    ch(&mut app, 'f');
    assert_eq!(app.session.ui.library.focus, LibFocus::Filters);
    ch(&mut app, 'f');
    assert_eq!(app.session.ui.library.focus, LibFocus::List);
    // The ancients have no column.
    ch(&mut app, '4');
    ch(&mut app, 'f');
    assert_eq!(app.session.ui.library.focus, LibFocus::List);
    assert!(!render(&mut app).contains("Filters"));
}

#[test]
pub(crate) fn the_enemy_list_filters_by_place_and_tier_and_says_where_they_live() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '3');
    let text = render(&mut app);
    assert!(
        text.contains("Place") && text.contains("Tier") && text.contains("( ) Name"),
        "{text}"
    );
    // The Barrow.
    press_filter(&mut app, 1, 1);
    let text = render(&mut app);
    assert!(
        text.contains("Grave Digger") && !text.contains("Mire Leech"),
        "{text}"
    );
    assert!(
        text.contains("Met in act 2, The Barrow (Sethe, Gravewarden)"),
        "{text}"
    );
    // Elites, then bosses.
    press_filter(&mut app, 2, 1);
    assert_eq!(app.library_len(), 4, "four elites in the barrow");
    press_filter(&mut app, 2, 1);
    press_filter(&mut app, 2, 1);
    press_filter(&mut app, 2, 2);
    assert_eq!(
        app.library_enemies(),
        vec![
            gloam_core::enemy::EnemyKind::Sexton,
            gloam_core::enemy::EnemyKind::CairnKing
        ]
    );
    let text = render(&mut app);
    assert!(
        text.contains("The Sexton") && text.contains("Boss"),
        "{text}"
    );
    // Every place has two, by HP.
    ch(&mut app, 'c');
    press_filter(&mut app, 2, 2);
    press_filter(&mut app, 0, 2);
    let text = render(&mut app);
    assert!(text.contains("(•) HP"), "{text}");
    assert_eq!(app.library_len(), 6, "two bosses for each act");
}

#[test]
pub(crate) fn every_screen_shows_the_version_and_commit() {
    let label = gloam_tui::version_label();
    assert!(label.starts_with("v") && label.contains(' '), "{label}");
    let mut app = App::main_menu(seed());
    assert!(render(&mut app).contains(&label), "title");
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::GutterRat]);
    assert!(render(&mut app).contains(&label), "combat");
}

#[test]
pub(crate) fn a_chest_opens_straight_onto_its_relic() {
    use gloam_core::map::NodeKind;
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    let chest = app
        .session
        .run
        .map
        .nodes
        .iter()
        .position(|n| n.kind == NodeKind::Treasure)
        .expect("a treasure floor");
    let below = app
        .session
        .run
        .map
        .nodes
        .iter()
        .position(|n| n.next.contains(&chest))
        .expect("a way in");
    app.session.run.position = Some(below);
    assert_eq!(app.session.screen(), Screen::Map);
    app.cursor = app
        .session
        .available_nodes()
        .iter()
        .position(|&n| n == chest)
        .unwrap();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Rewards);
    let text = render(&mut app);
    assert!(text.contains("A chest") && text.contains("Relic"), "{text}");
    assert!(!text.contains("Spoils"), "{text}");
    let relics = app.session.run.relics.len();
    key(&mut app, KeyCode::Enter); // take it
    assert_eq!(app.session.run.relics.len(), relics + 1);
}

#[test]
pub(crate) fn c_opens_the_combat_log_and_it_scrolls() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        ui.log = (1..=120).map(|i| format!("Entry number {i}.")).collect();
    }
    let text = render(&mut app);
    assert!(
        !text.contains("Combat log"),
        "hidden normally
{text}"
    );
    assert!(
        !text.contains("Entry number"),
        "no log lines on the combat screen\n{text}"
    );
    assert!(text.contains(" Log "), "the Log button, top right\n{text}");
    let top = text.lines().next().unwrap();
    assert!(top.find(" Log ") < top.find(" Map "), "{top}");
    ch(&mut app, 'c');
    assert_eq!(
        app.session.ui.viewer.open,
        Some(gloam_tui::app::Overlay::Log)
    );
    let text = render(&mut app);
    assert!(
        text.contains("Combat log") && text.contains("Entry number 120."),
        "{text}"
    );
    assert!(
        !text.contains("Entry number 1."),
        "only the newest fit
{text}"
    );

    // Scroll back: the keys and the wheel.
    key(&mut app, KeyCode::PageUp);
    assert_eq!(app.session.ui.viewer.scroll, 10);
    key(&mut app, KeyCode::Up);
    assert_eq!(app.session.ui.viewer.scroll, 11);
    mouse(&mut app, MouseEventKind::ScrollUp, 40, 20);
    assert_eq!(app.session.ui.viewer.scroll, 14);
    mouse(&mut app, MouseEventKind::ScrollDown, 40, 20);
    assert_eq!(app.session.ui.viewer.scroll, 11);
    let text = render(&mut app);
    assert!(
        !text.contains("Entry number 120."),
        "scrolled off
{text}"
    );
    key(&mut app, KeyCode::Home);
    let text = render(&mut app);
    assert!(text.contains("Entry number 1."), "{text}");
    assert!(
        app.session.ui.viewer.scroll < 120,
        "clamped to the oldest line"
    );
    key(&mut app, KeyCode::End);
    assert_eq!(app.session.ui.viewer.scroll, 0);

    // Esc closes it, and it starts at the newest line again.
    key(&mut app, KeyCode::PageUp);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.ui.viewer.open, None);
    ch(&mut app, 'c');
    assert_eq!(app.session.ui.viewer.scroll, 0);
    ch(&mut app, 'c');
    assert_eq!(app.session.ui.viewer.open, None, "c closes it too");
}

#[test]
pub(crate) fn clicking_the_log_opens_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    click_hit(&mut app, Hit::Log);
    assert_eq!(
        app.session.ui.viewer.open,
        Some(gloam_tui::app::Overlay::Log)
    );
}

#[test]
pub(crate) fn the_incense_tab_lists_every_incense_and_filters_them() {
    use gloam_core::incense::IncenseId;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '6');
    assert_eq!(app.session.ui.library.tab, LibTab::Incense);
    assert_eq!(app.library_len(), IncenseId::ALL.len());
    for (i, id) in IncenseId::ALL.into_iter().enumerate() {
        app.session.ui.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(id.name()), "{id:?}\n{text}");
        assert!(text.contains(id.verb()), "{id:?}");
        let words = id
            .description()
            .split_whitespace()
            .take(3)
            .collect::<Vec<_>>();
        assert!(
            words.iter().all(|w| text.contains(w)),
            "{id:?}: {words:?}\n{text}"
        );
    }
    let text = render(&mut app);
    assert!(
        text.contains("Reaches") && text.contains("Belongs to"),
        "{text}"
    );
    // One enemy only: the thrown ones.
    app.session.ui.library.cursor = 3;
    let all = app.library_len();
    press_filter(&mut app, 0, 4);
    let thrown = app.library_len();
    assert!(thrown > 0 && thrown < all);
    assert_eq!(app.session.ui.library.cursor, 0);
    assert!(app.library_incense().iter().all(|i| i.verb() == "Throw"));
    ch(&mut app, 'c');
    assert_eq!(app.library_len(), all);
}

#[test]
pub(crate) fn the_effects_tab_explains_every_status_and_card_word() {
    use gloam_middle::library::EffectItem;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '7');
    assert_eq!(app.session.ui.library.tab, LibTab::Effects);
    let all = EffectItem::all();
    assert_eq!(app.library_len(), all.len());
    for (i, e) in all.iter().enumerate() {
        app.session.ui.library.cursor = i;
        let text = render(&mut app);
        assert!(
            text.contains(e.name()),
            "{e:?}
{text}"
        );
        // All of what it does is in the detail.
        let words = e.explain().split_whitespace().collect::<Vec<_>>();
        assert!(
            words.iter().all(|w| text.contains(w)),
            "{e:?}: {words:?}
{text}"
        );
    }
    let text = render(&mut app);
    assert!(
        text.contains("Kind") && text.contains("Card word"),
        "{text}"
    );
    // Only the debuffs.
    app.session.ui.library.cursor = 5;
    press_filter(&mut app, 0, 1);
    assert_eq!(app.session.ui.library.cursor, 0);
    assert!(
        app.library_effects()
            .iter()
            .all(|e| e.kind() == gloam_middle::library::EffectKind::Debuff)
    );
    let text = render(&mut app);
    assert!(text.contains("Debuff") && text.contains("Weak"), "{text}");
    assert!(!text.contains("Exhaust"), "{text}");
}

#[test]
pub(crate) fn every_filter_label_fits_in_the_filter_column() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    for tab in ['1', '2', '3', '6', '7'] {
        ch(&mut app, tab);
        let groups = app.lib_filters().unwrap().groups();
        let text = render(&mut app);
        // The column's right edge: the frame, a column after the longest row.
        for g in &groups {
            assert!(text.contains(g.title), "{tab}: {}", g.title);
            for label in &g.labels {
                // A radio button is lit when it is the one chosen.
                let close = if g.radio { ") " } else { "] " };
                assert!(
                    text.contains(&format!("{close}{label}")),
                    "{tab}: {label} is clipped\n{text}"
                );
            }
        }
        // The footer too.
        assert!(text.contains("c: clear filters"), "{tab}\n{text}");
        // And the frame closes right after the text: nothing runs over it.
        let widest = groups
            .iter()
            .flat_map(|g| g.labels.iter().map(|l| l.chars().count()))
            .max()
            .unwrap();
        assert!(
            widest + 5 <= 18,
            "{tab}: a label needs {widest} + 5 columns"
        );
    }
}
