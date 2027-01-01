#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, library_anim::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*,
    quick_play::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- rendering ----------------------------------------------------------

#[test]
pub(crate) fn too_small_terminals_get_a_message() {
    let mut app = App::new(seed());
    let text = render_at(&mut app, 100, 30);
    assert!(text.contains("Terminal too small"), "{text}");
    assert!(text.contains("150x40"));
    assert!(app.hits.is_empty());
}

#[test]
pub(crate) fn input_is_ignored_while_the_terminal_is_too_small() {
    let mut app = App::new(seed());
    let before = render(&mut app);
    render_at(&mut app, 100, 30);
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'x');
    click(&mut app, 10, 10);
    let after = render(&mut app);
    assert_eq!(before, after);
    // Ctrl-C still reaches the app.
    app.handle_event(&Event::Key(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    )));
    assert!(app.confirm_quit);
}

#[test]
pub(crate) fn the_top_bar_shows_the_seed() {
    let mut app = App::new(seed());
    let text = render(&mut app);
    assert!(text.contains("K7QM-X2PA"), "{text}");
    assert!(text.contains("GLOAM"));
    assert!(text.contains(gloam_tui::icons::relic(app.session.run.relics[0])));
}

#[test]
pub(crate) fn the_ancient_screen_lists_the_boons() {
    let mut app = App::new(seed());
    assert_eq!(app.session.screen(), Screen::Ancient);
    let text = render(&mut app);
    assert!(text.contains(app.session.run.ancient.name()), "{text}");
    assert!(
        text.contains(app.session.run.ancient.greeting(app.session.run.character)),
        "{text}"
    );
    for b in &app.session.run.offers {
        assert!(text.contains(&b.name()), "{} missing\n{text}", b.name());
    }
    let choices = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Choice(_)))
        .count();
    assert_eq!(choices, app.session.run.offers.len());
}

#[test]
pub(crate) fn the_map_shows_nodes_and_registers_the_available_ones() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(text.contains("Choose your path"), "{text}");
    assert!(text.contains("Act 1"));
    assert!(text.contains("┃\u{edeb}┃"), "boss node missing\n{text}");
    let nodes = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Node(_)))
        .count();
    assert_eq!(nodes, app.session.available_nodes().len());
    assert!(nodes >= 2);
}

#[test]
pub(crate) fn the_combat_screen_shows_everything_you_need() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("End Turn"));
    assert!(text.contains("▐3/3▌"), "energy\n{text}");
    assert!(
        text.contains(gloam_tui::icons::DRAW),
        "the draw pile\n{text}"
    );
    // No frames or names on the characters: just health, under each portrait.
    let ui = app.session.combat.as_ref().unwrap();
    let hp = format!("HP {}/{}", ui.combat.player.hp, ui.combat.player.max_hp);
    assert!(text.contains(&hp), "{text}");
    for e in &ui.combat.enemies {
        let hp = format!("HP {}/{}", e.hp, e.max_hp);
        assert!(text.contains(&hp), "{hp} missing\n{text}");
    }
    assert!(
        !text.contains("The Haunter"),
        "names are in the hover box\n{text}"
    );
}

#[test]
pub(crate) fn a_full_hand_of_ten_fits_without_overlap() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        let card = ui.combat.hand[0];
        ui.combat_mut().hand = vec![card; 10];
    }
    render(&mut app);
    let mut rects: Vec<_> = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Card(_)))
        .map(|h| h.rect)
        .collect();
    assert_eq!(rects.len(), 10);
    rects.sort_by_key(|r| r.x);
    for pair in rects.windows(2) {
        assert!(pair[0].x < pair[1].x, "in order");
    }
    assert!(rects.last().unwrap().right() <= W);
}

#[test]
pub(crate) fn a_hand_nobody_points_at_rests_low_and_pointing_or_a_key_lifts_a_card() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 10]);
    app.session.combat.as_mut().unwrap().focused = false; // (set_hand selects the first card)
    let heights = |app: &mut App| -> Vec<u16> {
        render(app);
        (0..10)
            .map(|i| {
                app.hits
                    .iter()
                    .find(|h| h.hit == Hit::Card(i))
                    .unwrap()
                    .rect
                    .height
            })
            .collect()
    };
    // Nothing is pointed at: every card rests.
    assert_eq!(heights(&mut app), vec![4; 10]);
    // Pointing at one lifts it, and its neighbours step down.
    let r = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(5))
        .unwrap()
        .rect;
    mouse(&mut app, MouseEventKind::Moved, r.x + 3, r.y + 1);
    let lifted = heights(&mut app);
    assert_eq!(
        (lifted[5], lifted[4], lifted[6], lifted[3]),
        (15, 13, 13, 8)
    );
    // Moving off the cards lets go.
    mouse(&mut app, MouseEventKind::Moved, 5, 5);
    assert_eq!(heights(&mut app), vec![4; 10]);
    // A key brings the selected card up again.
    key(&mut app, KeyCode::Right);
    let by_key = heights(&mut app);
    assert_eq!(by_key.iter().filter(|h| **h == 15).count(), 1, "{by_key:?}");
}

#[test]
pub(crate) fn a_lifted_end_card_lets_go_of_the_controls_when_the_pointer_leaves() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 10]);
    render(&mut app);
    let r = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(9))
        .unwrap()
        .rect;
    mouse(&mut app, MouseEventKind::Moved, r.x + 10, r.y + 1);
    render(&mut app);
    // The last card reaches over the Discard pile, next to End Turn.
    let end = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Pile(PileKind::Discard))
        .unwrap()
        .rect;
    let lifted = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(9))
        .unwrap()
        .rect;
    let px = lifted.x.max(end.x);
    let at = |app: &App, x: u16, y: u16| {
        app.hits
            .iter()
            .rev()
            .find(|h| h.rect.contains(ratatui::layout::Position::new(x, y)))
            .map(|h| h.hit)
    };
    assert_eq!(
        at(&app, px, end.y + 1),
        Some(Hit::Card(9)),
        "covered while pointed at"
    );
    mouse(&mut app, MouseEventKind::Moved, 5, 5);
    render(&mut app);
    assert_eq!(
        at(&app, px, end.y + 1),
        Some(Hit::Pile(PileKind::Discard)),
        "free again"
    );
}

#[test]
pub(crate) fn a_card_still_flying_in_has_no_mouse_area() {
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    render(&mut app);
    assert!(
        app.hits.iter().all(|h| !matches!(h.hit, Hit::Card(_))),
        "nothing to point at yet"
    );
    settle(&mut app);
    assert!(app.hits.iter().any(|h| matches!(h.hit, Hit::Card(_))));
}

#[test]
pub(crate) fn flying_cards_find_a_hand_card_where_it_is_drawn_and_the_slide_aims_at_its_home() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 6]);
    app.session.combat.as_mut().unwrap().select(2);
    render(&mut app);
    let hand = app.session.combat.as_ref().unwrap().combat.hand.clone();
    assert_eq!(app.anchors.hand.len(), 6);
    assert_eq!(app.anchors.hand_drawn.len(), 6);
    for (i, card) in hand.iter().enumerate() {
        let drawn = app.anchors.hand_rect(card.uid).expect("a drawn rect");
        let hit = app
            .hits
            .iter()
            .find(|h| h.hit == Hit::Card(i))
            .unwrap()
            .rect;
        assert_eq!((drawn.x, drawn.y), (hit.x, hit.y), "card {i}");
        assert_eq!(
            drawn.height, 15,
            "the whole card, which runs off the bottom"
        );
    }
}

#[test]
pub(crate) fn playing_a_card_closes_the_gap_by_sliding_the_rest_to_the_center() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = animated_fight(&[EnemyKind::MireLeech]);
    settle(&mut app);
    set_hand(&mut app, &[CardId::Cut; 5]);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat_mut()
        .player
        .energy = 3;
    app.session.combat.as_mut().unwrap().select(1);
    // Let the hand settle where it is, so there is a position to slide from.
    render(&mut app);
    app.tick(100);
    render(&mut app);
    let xs = |app: &App| -> Vec<(usize, u16)> {
        let mut v: Vec<(usize, u16)> = app
            .hits
            .iter()
            .filter_map(|h| match h.hit {
                Hit::Card(i) => Some((i, h.rect.x)),
                _ => None,
            })
            .collect();
        v.sort();
        v
    };
    let before = xs(&app);
    key(&mut app, KeyCode::Enter); // aim
    key(&mut app, KeyCode::Enter); // play card 1
    render(&mut app);
    let right_after = xs(&app);
    assert_eq!(right_after.len(), 4);
    // The cards have not jumped: the first one is still where it was.
    assert_eq!(right_after[0].1, before[0].1, "{before:?} {right_after:?}");
    app.tick(40);
    render(&mut app);
    let moving = xs(&app);
    assert_ne!(moving[0].1, right_after[0].1, "they slide");
    settle(&mut app);
    let after = xs(&app);
    // Closed up and centered: four cards a card and a column apart, in the middle.
    for pair in after.windows(2) {
        assert_eq!(
            pair[1].1 - pair[0].1,
            gloam_tui::widgets::CARD_W + 1,
            "{after:?}"
        );
    }
    let left = after[0].1;
    let right = W - (after[3].1 + gloam_tui::widgets::CARD_W);
    assert!(left.abs_diff(right) <= 1, "{left} / {right}");
}

#[test]
pub(crate) fn the_hand_shows_less_of_a_card_the_further_it_is_from_the_selected_one() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 10]);
    app.session.combat.as_mut().unwrap().select(0);
    render(&mut app);
    let height = |app: &App, i: usize| {
        app.hits
            .iter()
            .find(|h| h.hit == Hit::Card(i))
            .unwrap()
            .rect
            .height
    };
    // The whole card; most of it; the picture and a line of text; the name and the top of
    // the picture.
    let got: Vec<u16> = [0, 1, 2, 3, 9].iter().map(|&i| height(&app, i)).collect();
    assert_eq!(got, vec![15, 13, 8, 4, 4]);
    // Every card hangs from the bottom edge of the window.
    for i in 0..10 {
        let r = app
            .hits
            .iter()
            .find(|h| h.hit == Hit::Card(i))
            .unwrap()
            .rect;
        assert_eq!(r.bottom(), H, "card {i}");
    }
}

#[test]
pub(crate) fn a_resting_card_shows_its_name_and_the_top_of_its_picture() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 7]);
    app.session.combat.as_mut().unwrap().select(0);
    let text = render(&mut app);
    let rows: Vec<&str> = text.lines().collect();
    let r = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(5))
        .unwrap()
        .rect;
    // (The left of a resting card is under its neighbour.)
    assert!(rows[r.y as usize].contains('╮'), "{}", rows[r.y as usize]);
    assert!(
        rows[r.y as usize + 1].contains("Cut"),
        "{}",
        rows[r.y as usize + 1]
    );
    // No rules text for a card that far away: only its first rows are on screen.
    assert_eq!(r.height, 4);
    let own: String = rows[r.y as usize..]
        .iter()
        .map(|row| {
            row.chars()
                .skip(r.x as usize)
                .take(r.width as usize)
                .collect::<String>()
        })
        .collect();
    assert!(!own.contains("Deal"), "{own}");
}

#[test]
pub(crate) fn hovering_a_card_selects_and_lifts_it_and_it_stays_under_the_pointer() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 10]);
    app.session.combat.as_mut().unwrap().select(0);
    render(&mut app);
    let r = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(5))
        .unwrap()
        .rect;
    // (Where card 4 is in front of it, the pointer would be on card 4.)
    mouse(&mut app, MouseEventKind::Moved, r.x + 10, r.y + 1);
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 5);
    render(&mut app);
    let lifted = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(5))
        .unwrap()
        .rect;
    assert_eq!(lifted.height, 15);
    assert!(lifted.y < r.y);
    // Move up the lifted card, where only it is: still the same card.
    mouse(&mut app, MouseEventKind::Moved, lifted.x + 5, lifted.y + 1);
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 5);
}

#[test]
pub(crate) fn a_small_hand_does_not_overlap_and_a_big_one_overlaps_less_around_the_pointer() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    let rects = |app: &mut App, n: usize| -> Vec<ratatui::layout::Rect> {
        render(app);
        (0..n)
            .map(|i| {
                app.hits
                    .iter()
                    .find(|h| h.hit == Hit::Card(i))
                    .unwrap()
                    .rect
            })
            .collect()
    };
    // Four cards: side by side, one column apart.
    set_hand(&mut app, &[CardId::Cut; 4]);
    let four = rects(&mut app, 4);
    for pair in four.windows(2) {
        assert!(pair[0].right() <= pair[1].x + 1, "{pair:?}");
    }
    // Ten at rest: a few columns shared.
    set_hand(&mut app, &[CardId::Cut; 10]);
    app.session.combat.as_mut().unwrap().focused = false;
    let rest = rects(&mut app, 10);
    assert_eq!(rest[1].x - rest[0].x, gloam_tui::widgets::CARD_W + 1 - 4);
    // Pointing at card 5 opens its neighbours up.
    let r = rest[5];
    mouse(&mut app, MouseEventKind::Moved, r.x + 2, r.y + 1);
    let near = rects(&mut app, 10);
    assert_eq!(near[5].x, rest[5].x, "the card you point at stays put");
    let w = gloam_tui::widgets::CARD_W;
    assert_eq!(near[5].x - near[4].x, w + 1);
    assert_eq!(near[6].x - near[5].x, w + 1);
    assert_eq!(near[9].x - near[8].x, w + 1 - 4);
    assert!(near[9].right() <= W);
}

#[test]
pub(crate) fn a_lifted_end_card_covers_the_controls_and_a_click_goes_to_the_card() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 10]);
    app.session.combat.as_mut().unwrap().select(9);
    render(&mut app);
    let card = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(9))
        .unwrap()
        .rect;
    // At ten cards the last one reaches over the Discard pile, next to End Turn.
    let end = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Pile(PileKind::Discard))
        .unwrap()
        .rect;
    let (x, y) = (card.x.max(end.x), end.y + 1);
    assert!(
        card.y < end.y && x < card.right() && x < end.right(),
        "{card:?} {end:?}"
    );
    let top = app
        .hits
        .iter()
        .rev()
        .find(|h| h.rect.contains(ratatui::layout::Position::new(x, y)))
        .unwrap();
    assert_eq!(top.hit, Hit::Card(9));
}

#[test]
pub(crate) fn the_stage_is_31_rows_at_150x40() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    assert_eq!(app.anchors.center.height, 31);
}

#[test]
pub(crate) fn aiming_lowers_the_aimed_card_and_the_ones_beside_it_and_escape_raises_them() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::MireLeech, EnemyKind::MireLeech]);
    set_hand(&mut app, &[CardId::Cut; 7]);
    app.session.combat.as_mut().unwrap().select(3);
    let heights = |app: &mut App| -> Vec<u16> {
        render(app);
        (0..7)
            .map(|i| {
                app.hits
                    .iter()
                    .find(|h| h.hit == Hit::Card(i))
                    .unwrap()
                    .rect
                    .height
            })
            .collect()
    };
    assert_eq!(heights(&mut app), vec![4, 8, 13, 15, 13, 8, 4]);
    key(&mut app, KeyCode::Enter); // aim
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    assert_eq!(heights(&mut app), vec![4, 4, 8, 13, 8, 4, 4]);
    key(&mut app, KeyCode::Esc);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_none());
    assert_eq!(heights(&mut app)[3], 15);
}

#[test]
pub(crate) fn aiming_an_incense_lowers_the_hand_too() {
    use gloam_core::card::CardId;
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 5]);
    app.session.combat.as_mut().unwrap().combat_mut().incense[0] = Some(IncenseId::Needle);
    app.session.combat.as_mut().unwrap().select(2);
    render(&mut app);
    let before = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(2))
        .unwrap()
        .rect
        .height;
    key(&mut app, KeyCode::F(1));
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    render(&mut app);
    let after = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(2))
        .unwrap()
        .rect
        .height;
    assert!(after < before, "{after} < {before}");
}
