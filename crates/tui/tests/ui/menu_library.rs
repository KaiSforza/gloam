#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, mouse::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- main menu and library ----------------------------------------------

pub(crate) fn menu_app() -> App {
    App::main_menu(seed())
}

pub(crate) fn type_text(app: &mut App, text: &str) {
    text.chars().for_each(|c| ch(app, c));
}

#[test]
pub(crate) fn the_main_menu_shows_the_logo_the_entries_and_the_seed() {
    let mut app = menu_app();
    assert_eq!(app.session.screen(), Screen::Title);
    let text = render(&mut app);
    assert!(text.contains("██████"), "{text}");
    for art in ["╲│╱", "│✦│", "╌╌"] {
        assert!(text.contains(art), "{art} missing from title art");
    }
    for want in ["Start run", "Library", "Settings", "Quit"] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    assert!(!text.contains("HP "), "no run bar on the menu\n{text}");
    assert!(
        !text.contains("Seed ") && !text.contains("Animations "),
        "{text}"
    );
}

#[test]
pub(crate) fn the_title_lantern_and_reflection_glow_only_with_animations_on() {
    use gloam_tui::anim::AnimSpeed;

    let mut app = menu_app();
    let still = render_buf(&mut app);
    let (lantern, reflection) = {
        let cells = (0..H).flat_map(|y| (0..W).map(move |x| (x, y)));
        let lantern = cells
            .clone()
            .find(|&pos| still[pos].symbol() == "✦")
            .unwrap();
        let reflection = cells
            .filter(|&(_, y)| y > lantern.1)
            .find(|&pos| still[pos].symbol() == "·")
            .unwrap();
        (lantern, reflection)
    };

    app.tick(950);
    let off = render_buf(&mut app);
    assert_eq!(off[lantern], still[lantern]);
    assert_eq!(off[reflection], still[reflection]);

    app.set_anim_speed(AnimSpeed::Normal);
    let before = render_buf(&mut app);
    app.tick(950);
    let after = render_buf(&mut app);
    for pos in [lantern, reflection] {
        assert_eq!(before[pos].symbol(), after[pos].symbol());
        assert_ne!(before[pos].fg, after[pos].fg);
    }

    app.set_anim_speed(AnimSpeed::Off);
    let off_again = render_buf(&mut app);
    assert_eq!(off_again[lantern], still[lantern]);
    assert_eq!(off_again[reflection], still[reflection]);
}

/// The start-run dialog, where the seed lives.
pub(crate) fn new_run_app() -> App {
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.mode, Mode::NewRun);
    app
}

#[test]
pub(crate) fn starting_a_run_uses_the_seed_in_the_field() {
    let mut app = menu_app();
    assert!(!app.session.run_started);
    key(&mut app, KeyCode::Enter); // Start run
    key(&mut app, KeyCode::Enter); // Begin
    assert_eq!(app.session.mode, Mode::Run);
    assert_eq!(app.session.screen(), Screen::Ancient);
    assert_eq!(app.session.run.seed, seed());
    assert!(app.session.run_started);
}

#[test]
pub(crate) fn starting_a_run_plays_the_bog_and_any_key_skips_it_without_acting() {
    let mut app = menu_app();
    app.set_anim_speed(AnimSpeed::Normal);
    render(&mut app);
    key(&mut app, KeyCode::Enter); // Start run
    render(&mut app);
    key(&mut app, KeyCode::Enter); // Begin
    assert_eq!(app.session.mode, Mode::Run);
    render(&mut app);
    assert!(app.anim.in_intro(), "the bog plays");
    assert!(app.animating());
    let cursor = app.cursor;
    key(&mut app, KeyCode::Down);
    assert!(!app.anim.in_intro(), "any key skips it");
    assert_eq!(app.cursor, cursor, "and that key does nothing else");
    render(&mut app);
    assert!(!app.anim.in_intro());
    // The next key is for the game.
    key(&mut app, KeyCode::Down);
    assert_ne!(app.cursor, cursor);
}

#[test]
pub(crate) fn the_bog_is_skipped_when_animations_are_off() {
    let mut app = menu_app();
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    assert!(!app.anim.in_intro());
    assert!(!app.animating());
}

#[test]
pub(crate) fn only_going_into_a_run_plays_the_bog() {
    let mut app = menu_app();
    app.set_anim_speed(AnimSpeed::Normal);
    render(&mut app);
    key(&mut app, KeyCode::Enter); // the new-run dialog: a wipe, not the bog
    render(&mut app);
    assert!(!app.anim.in_intro());
    assert!(app.anim.in_transition());
}

#[test]
pub(crate) fn r_picks_a_new_random_seed() {
    let mut app = new_run_app();
    ch(&mut app, 'r');
    assert_ne!(app.session.menu.seed, seed());
    let text = render(&mut app);
    assert!(text.contains(&app.session.menu.seed.to_string()), "{text}");
    key(&mut app, KeyCode::Enter); // Begin
    assert_eq!(app.session.run.seed, app.session.menu.seed);
}

#[test]
pub(crate) fn a_seed_can_be_typed_in() {
    let mut app = App::main_menu(Seed::from_bits(5));
    key(&mut app, KeyCode::Enter); // Start run
    ch(&mut app, 'e');
    assert!(app.session.menu.editing.is_some());
    type_text(&mut app, "k7qm-x2pa");
    let text = render(&mut app);
    assert!(
        text.contains("K7QM-X2PA█"),
        "typed text shows with a cursor\n{text}"
    );
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.menu.editing, None);
    assert_eq!(app.session.menu.seed, seed());
    key(&mut app, KeyCode::Enter); // Begin
    assert_eq!(app.session.run.seed, seed());
}

#[test]
pub(crate) fn letters_that_are_menu_keys_can_be_typed_into_the_seed() {
    let mut app = new_run_app();
    ch(&mut app, 'e');
    for c in ['q', 'r', 'e', 'j', 'k'] {
        ch(&mut app, c);
    }
    assert!(!app.session.quit);
    assert_eq!(app.session.menu.seed, seed(), "r did not randomize");
    assert_eq!(app.session.menu.editing.as_deref(), Some("QREJK"));
    key(&mut app, KeyCode::Backspace);
    assert_eq!(app.session.menu.editing.as_deref(), Some("QREJ"));
}

#[test]
pub(crate) fn seed_input_is_capped_and_a_bad_seed_is_refused() {
    let mut app = new_run_app();
    ch(&mut app, 'e');
    type_text(&mut app, "0123456789");
    assert_eq!(app.session.menu.editing.as_deref(), Some("01234567"));

    // Too short.
    let mut app = new_run_app();
    ch(&mut app, 'e');
    type_text(&mut app, "k7");
    key(&mut app, KeyCode::Enter);
    assert!(app.session.menu.editing.is_some(), "still editing");
    assert_eq!(app.session.menu.seed, seed());
    assert!(render(&mut app).contains("Not a seed"));

    // A character outside the alphabet.
    let mut app = new_run_app();
    ch(&mut app, 'e');
    type_text(&mut app, "uuuuuuuu");
    key(&mut app, KeyCode::Enter);
    assert!(app.session.menu.editing.is_some());
    assert_eq!(app.session.menu.seed, seed());
}

#[test]
pub(crate) fn escape_abandons_a_seed_edit() {
    let mut app = new_run_app();
    ch(&mut app, 'e');
    type_text(&mut app, "abc");
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.menu.editing, None);
    assert_eq!(app.session.menu.seed, seed());
    assert!(!app.session.quit);
}

#[test]
pub(crate) fn the_seed_field_works_with_the_mouse() {
    let mut app = menu_app();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(0));
    assert_eq!(app.session.mode, Mode::NewRun);
    render(&mut app);
    click_hit(&mut app, Hit::CharSeed);
    assert!(app.session.menu.editing.is_some());
    type_text(&mut app, "7qmx2pak");
    render(&mut app);
    // Clicking Begin commits the seed first, then begins.
    click_hit(&mut app, Hit::CharBegin);
    assert_eq!(app.session.mode, Mode::Run);
    assert_eq!(app.session.run.seed.to_string(), "7QMX-2PAK");
}

#[test]
pub(crate) fn quitting_from_the_menu_needs_no_confirmation() {
    let mut app = menu_app();
    ch(&mut app, 'q');
    assert!(app.session.quit);

    let mut app = menu_app();
    ctrl_c(&mut app);
    assert!(app.session.quit);

    let mut app = menu_app();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(5));
    assert!(app.session.quit);
}

#[test]
pub(crate) fn the_menu_cursor_follows_the_mouse() {
    let mut app = menu_app();
    render(&mut app);
    let (x, y) = center_of(&app, Hit::Choice(2));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.cursor, 2);
}

#[test]
pub(crate) fn the_library_opens_from_the_menu_and_returns_to_it() {
    let mut app = menu_app();
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.mode, Mode::Library);
    assert_eq!(app.session.screen(), Screen::Library);
    let text = render(&mut app);
    assert!(
        text.contains("Library") && text.contains(&format!("Cards ({})", CardId::ALL.len())),
        "{text}"
    );
    assert!(text.contains("Cut") && text.contains("Shroud"), "{text}");
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Title);
    assert_eq!(app.cursor, 2, "the highlight stays on Library");
    assert!(!app.session.quit);
}

#[test]
pub(crate) fn the_library_has_cards_relics_and_enemies() {
    let mut app = menu_app();
    ch(&mut app, '3'); // third entry: Library
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '2');
    assert_eq!(app.session.ui.library.tab, LibTab::Relics);
    let text = render(&mut app);
    for (i, r) in gloam_core::relic::RelicId::ALL.iter().enumerate() {
        app.session.ui.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(r.name()), "{} missing\n{text}", r.name());
    }
    app.session.ui.library.cursor = 0;
    assert!(
        text.contains("draw 2 extra cards"),
        "first relic's text\n{text}"
    );

    ch(&mut app, '3');
    assert_eq!(app.session.ui.library.tab, LibTab::Enemies);
    for (i, k) in gloam_core::enemy::EnemyKind::ALL.iter().enumerate() {
        app.session.ui.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(k.name()), "{} missing\n{text}", k.name());
    }
    app.session.ui.library.cursor = 0;
    let text = render(&mut app);
    assert!(text.contains("Moves") && text.contains("Bite"), "{text}");
    assert!(text.contains("Deal 5 damage"), "{text}");
    assert!(text.contains("Leech Pair (fight)"), "{text}");
    assert!(text.contains("HP 11-15"), "{text}");

    // Down picks the next enemy.
    key(&mut app, KeyCode::Down);
    let text = render(&mut app);
    assert!(
        text.contains("Flicker") && text.contains("Gain 6 Block"),
        "{text}"
    );
}

#[test]
pub(crate) fn every_card_can_be_reached_and_seen_in_the_library() {
    let mut app = menu_app();
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    for (i, id) in gloam_core::card::CardId::ALL.into_iter().enumerate() {
        let text = render(&mut app);
        assert!(
            text.contains(id.def().name),
            "card {i} {} isn't on screen\n{text}",
            id.def().name
        );
        assert!(text.contains(id.rarity().name()), "{text}");
        key(&mut app, KeyCode::Right);
    }
    assert_eq!(
        app.session.ui.library.cursor,
        CardId::ALL.len() - 1,
        "stops at the last card"
    );
}

#[test]
pub(crate) fn the_card_grid_scrolls_by_rows() {
    let mut app = menu_app();
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    assert_eq!(app.session.ui.library.scroll, 0);
    key(&mut app, KeyCode::Down); // row 1
    assert_eq!(
        (app.session.ui.library.cursor, app.session.ui.library.scroll),
        (5, 0)
    );
    key(&mut app, KeyCode::Down); // row 2: scrolls
    assert_eq!(
        (app.session.ui.library.cursor, app.session.ui.library.scroll),
        (10, 1)
    );
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::Up);
    assert_eq!(
        (app.session.ui.library.cursor, app.session.ui.library.scroll),
        (0, 0)
    );
    key(&mut app, KeyCode::End);
    let last = CardId::ALL.len() - 1;
    assert_eq!(app.session.ui.library.cursor, last);
    assert_eq!(app.session.ui.library.scroll, last / 5 - 1);
}

#[test]
pub(crate) fn the_library_works_with_the_mouse() {
    let mut app = menu_app();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(2));
    render(&mut app);
    click_hit(&mut app, Hit::LibTab(2));
    assert_eq!(app.session.ui.library.tab, LibTab::Enemies);
    render(&mut app);
    click_hit(&mut app, Hit::LibItem(2));
    assert_eq!(app.session.ui.library.cursor, 2);
    let text = render(&mut app);
    assert!(
        text.contains("Rot Hound") && text.contains("Lunge"),
        "{text}"
    );
    click_hit(&mut app, Hit::LibBack);
    assert_eq!(app.session.screen(), Screen::Title);

    // Right-click also goes back.
    render(&mut app);
    click_hit(&mut app, Hit::Choice(2));
    assert_eq!(app.session.screen(), Screen::Library);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Right), 5, 5);
    assert_eq!(app.session.screen(), Screen::Title);
}

#[test]
pub(crate) fn tab_cycles_the_library_tabs() {
    let mut app = menu_app();
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    for want in &LibTab::ALL[1..] {
        key(&mut app, KeyCode::Tab);
        assert_eq!(app.session.ui.library.tab, *want);
    }
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.session.ui.library.tab, LibTab::Cards);
    key(&mut app, KeyCode::BackTab);
    assert_eq!(app.session.ui.library.tab, *LibTab::ALL.last().unwrap());
}

#[test]
pub(crate) fn the_characters_tab_shows_each_character_whole() {
    use gloam_core::character::Character;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '5');
    assert_eq!(app.session.ui.library.tab, LibTab::Characters);
    assert_eq!(app.library_len(), Character::ALL.len());
    for (i, who) in Character::ALL.into_iter().enumerate() {
        app.session.ui.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(who.name()), "{who:?}\n{text}");
        assert!(text.contains(who.tagline()), "{who:?}");
        assert!(text.contains(who.starter_relic().name()), "{who:?}");
        assert!(text.contains("Starting deck (12 cards)"), "{who:?}");
        assert!(
            text.contains(&format!("Health  {}", who.spec().starting_hp())),
            "{who:?}"
        );
        assert!(
            text.contains(&format!("Energy  {} a turn", who.base_energy())),
            "{who:?}"
        );
        // Every card of the deck, with how many.
        let deck = who.starter_deck();
        for id in &deck {
            let n = deck.iter().filter(|c| *c == id).count();
            assert!(
                text.contains(&format!("{n}× {}", id.def().name)),
                "{who:?}: {} x{n}\n{text}",
                id.def().name
            );
        }
        // The whole figure, every row of it, head to hem.
        for (y, row) in gloam_tui::art::character(who).iter().enumerate() {
            assert!(
                text.contains(row.trim()),
                "{who:?}: row {y} of the art is missing\n{text}"
            );
        }
    }
    // It has no filter column.
    assert!(!render(&mut app).contains("Filters"));
}

#[test]
pub(crate) fn enter_on_an_ancient_opens_their_whole_picture_and_a_key_closes_it() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '4');
    key(&mut app, KeyCode::Down);
    assert!(!app.lib_ui.art);
    let text = render(&mut app);
    assert!(text.contains("See the whole picture"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert!(app.lib_ui.art);
    let text = render(&mut app);
    // Full screen: no tabs or list, the name and a way out.
    assert!(
        !text.contains("Relics (") && text.contains("Esc, Enter or a click goes back"),
        "{text}"
    );
    assert!(text.contains("Sethe, Gravewarden"), "{text}");
    // The picture itself is under the banner, not just the words.
    let art = gloam_tui::art::ancient(gloam_core::ancient::Ancient::ALL[1]);
    let row = art
        .iter()
        .map(|r| r.trim())
        .find(|r| r.chars().count() > 6)
        .unwrap();
    assert!(
        text.lines().skip(3).any(|l| l.contains(row)),
        "the picture is not drawn: {row:?}\n{text}"
    );
    // Keys that do something else in the library do nothing here, except the ways out.
    ch(&mut app, '1');
    assert!(app.lib_ui.art && app.session.ui.library.tab == LibTab::Ancients);
    // Nor does the pointer: it keeps the choice it had.
    for kind in [
        MouseEventKind::Moved,
        MouseEventKind::Drag(MouseButton::Left),
        MouseEventKind::ScrollDown,
    ] {
        mouse(&mut app, kind, 40, 12);
    }
    assert!(app.lib_ui.art);
    assert_eq!(app.session.ui.library.cursor, 1);
    key(&mut app, KeyCode::Esc);
    assert!(!app.lib_ui.art);
    assert_eq!(
        app.session.mode,
        Mode::Library,
        "Esc closed the picture, not the library"
    );
    assert_eq!(app.session.ui.library.cursor, 1);
}

#[test]
pub(crate) fn the_ancients_picture_opens_from_its_button_and_from_a_second_click() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '4');
    render(&mut app);
    let (x, y) = center_of(&app, Hit::LibArt);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), x, y);
    assert!(app.lib_ui.art);
    // Any click goes back.
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 5, 5);
    assert!(!app.lib_ui.art);
    // Pointing at an ancient is not the first click: that only selects them; a second
    // click on the same one opens the picture.
    render(&mut app);
    let (lx, ly) = center_of(&app, Hit::LibItem(2));
    mouse(&mut app, MouseEventKind::Moved, lx, ly);
    assert!(!app.lib_ui.art && app.session.ui.library.cursor == 2);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), lx, ly);
    assert!(!app.lib_ui.art, "the first click only selects");
    render(&mut app);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), lx, ly);
    assert!(app.lib_ui.art);
    // The picture moves, so the app asks for quick redraws while it is up.
    assert!(app.animating() || !app.anim.enabled());
    // After it closes, getting it back takes two clicks again.
    key(&mut app, KeyCode::Esc);
    render(&mut app);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), lx, ly);
    assert!(!app.lib_ui.art, "one click only selects");
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), lx, ly);
    assert!(app.lib_ui.art);
}

#[test]
pub(crate) fn pointing_at_a_row_of_a_long_list_does_not_scroll_it_under_the_pointer() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '7');
    // Jump to the end, so the list is scrolled a long way.
    key(&mut app, KeyCode::End);
    render(&mut app);
    let top = app.lib_ui.list_top;
    assert!(top > 0, "the list is scrolled");
    // Point at the first visible row, then click: it picks what is under the pointer.
    let (x, y) = center_of(&app, Hit::LibItem(top));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    render(&mut app);
    assert_eq!(app.lib_ui.list_top, top, "the list stayed put");
    assert_eq!(app.session.ui.library.cursor, top);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), x, y);
    assert_eq!(
        app.session.ui.library.cursor, top,
        "the click picked the row it was on"
    );
}

#[test]
pub(crate) fn the_library_lists_the_ancients_with_what_they_offer() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '4');
    assert_eq!(app.session.ui.library.tab, LibTab::Ancients);
    assert_eq!(app.library_len(), 3);
    let text = render(&mut app);
    assert!(text.contains("Ancients (3)"), "{text}");
    for a in gloam_core::ancient::Ancient::ALL {
        assert!(text.contains(a.name()), "{} missing\n{text}", a.name());
    }
    assert!(
        !text.contains("Sort:") && !text.contains("Rarity:"),
        "{text}"
    );
    // Each one shows its relics, with their icons.
    for (i, a) in gloam_core::ancient::Ancient::ALL.into_iter().enumerate() {
        app.session.ui.library.cursor = i;
        let text = render(&mut app);
        assert!(
            text.contains("Gifts") && text.contains("Bargains"),
            "{text}"
        );
        for t in [
            gloam_core::ancient::Tier::Gift,
            gloam_core::ancient::Tier::Bargain,
        ] {
            for b in a.pool(t) {
                if let gloam_core::ancient::Gain::Relic(r) = b.gain {
                    assert!(text.contains(r.name()), "{} missing\n{text}", r.name());
                    assert!(text.contains(gloam_tui::icons::relic(r)), "{r:?}\n{text}");
                }
            }
        }
        for boss in gloam_core::encounter::EncounterId::bosses(a) {
            assert!(text.contains(boss.name()), "{}\n{text}", boss.name());
        }
    }
}

#[test]
pub(crate) fn a_max_hp_price_built_into_a_relic_reads_like_the_ancients_own() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '4');
    // Orrin's Tithe Chest and Sethe's Bloodied Banner, beside Brazier Coal's (10% max HP).
    for (who, price, gone) in [
        (0, "(10 max HP)", "lose 10 max HP"),
        (1, "(12 max HP)", "lose 12 max HP"),
    ] {
        app.session.ui.library.cursor = who;
        let text = render(&mut app);
        assert!(text.contains(price), "{price}\n{text}");
        assert!(!text.contains(gone), "said twice: {gone}\n{text}");
    }
}

/// The color of the first cell where `needle` starts on the screen.
pub(crate) fn color_of(buf: &Buffer, needle: &str) -> Option<ratatui::style::Color> {
    for y in 0..buf.area.height {
        let row: String = (0..buf.area.width)
            .map(|x| buf[(x, y)].symbol().to_string())
            .collect();
        if let Some(at) = row.find(needle) {
            let x = row[..at].chars().count() as u16;
            return Some(buf[(x, y)].fg);
        }
    }
    None
}

#[test]
pub(crate) fn the_price_of_a_relic_is_red_in_the_library() {
    use gloam_core::relic::RelicId;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '2');
    for (id, good, price) in [
        (
            RelicId::ChaliceOfRot,
            "Apply 6 Poison to ALL enemies at the start of combat.",
            "You can't heal at",
        ),
        (
            RelicId::OverfullSatchel,
            "Draw 2 extra cards each turn.",
            "Lose 3 HP at the start of each combat.",
        ),
    ] {
        app.session.ui.library.cursor = app.library_relics().iter().position(|r| *r == id).unwrap();
        let buf = render_buf(&mut app);
        assert_eq!(color_of(&buf, price), Some(theme::BAD), "{id:?}");
        let c = color_of(&buf, good).unwrap_or_else(|| panic!("{id:?}: {good}"));
        assert_ne!(c, theme::BAD, "{id:?}");
    }
}

#[test]
pub(crate) fn library_relics_show_their_icon_and_no_shop_price() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '2');
    let relic = app.library_relics()[0];
    let text = render(&mut app);
    assert!(
        text.contains(&format!(
            "{} {}",
            gloam_tui::icons::relic(relic),
            relic.name()
        )),
        "{text}"
    );
    assert!(
        !text.contains("gold in a shop") && !text.contains("Costs"),
        "{text}"
    );
    // Every relic's icon is on its list row.
    let rows = text.matches(gloam_tui::icons::relic(relic)).count();
    assert!(rows >= 2, "the list row and the detail: {rows}");
}

#[test]
pub(crate) fn the_quit_dialog_can_leave_the_run_saved_for_the_menu() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'q');
    let text = render(&mut app);
    assert!(text.contains("Menu (m)"), "{text}");
    ch(&mut app, 'm');
    assert!(!app.session.quit);
    assert_eq!(app.session.screen(), Screen::Title);
    assert!(app.session.combat.is_none());
    assert_eq!(
        app.session.menu.seed,
        seed(),
        "the seed is kept so you can replay it"
    );

    // The run is kept, for Continue.
    assert!(app.session.resume.is_some());
}

#[test]
pub(crate) fn the_dialog_menu_button_works_with_the_mouse() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    render(&mut app);
    click_hit(&mut app, Hit::ConfirmMenu);
    assert_eq!(app.session.mode, Mode::Menu);
    assert!(!app.session.quit && !app.confirm_quit);
}

#[test]
pub(crate) fn game_over_leads_back_to_the_menu() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.phase = Phase::Lost;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::GameOver);
    key(&mut app, KeyCode::Enter); // Main menu
    assert_eq!(app.session.screen(), Screen::Title);
    assert!(!app.session.quit);
}

#[test]
pub(crate) fn random_input_on_the_menu_and_library_never_panics() {
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = move |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % n
    };
    for n in 0..20u64 {
        let mut app = App::main_menu(Seed::from_bits(n));
        for step in 0..300 {
            if app.session.quit {
                app = App::main_menu(Seed::from_bits(n));
            }
            match next(4) {
                0 => {
                    let codes = [
                        KeyCode::Enter,
                        KeyCode::Esc,
                        KeyCode::Up,
                        KeyCode::Down,
                        KeyCode::Left,
                        KeyCode::Right,
                        KeyCode::Tab,
                        KeyCode::BackTab,
                        KeyCode::Backspace,
                        KeyCode::Home,
                        KeyCode::End,
                    ];
                    key(&mut app, codes[next(codes.len() as u64) as usize]);
                }
                1 => ch(&mut app, (b'a' + next(26) as u8) as char),
                2 => ch(&mut app, (b'0' + next(10) as u8) as char),
                _ => {
                    let kinds = [
                        MouseEventKind::Moved,
                        MouseEventKind::Down(MouseButton::Left),
                        MouseEventKind::Down(MouseButton::Right),
                        MouseEventKind::ScrollUp,
                        MouseEventKind::ScrollDown,
                    ];
                    let kind = kinds[next(kinds.len() as u64) as usize];
                    mouse(&mut app, kind, next(150) as u16, next(40) as u16);
                }
            }
            if step % 3 == 0 {
                render(&mut app);
            }
        }
    }
}
