//! UI tests: render screens into an in-memory terminal, drive them with
//! keyboard and mouse events, and fuzz with random input.

use gloam_core::card::CardId;
use gloam_core::character::Character;
use gloam_core::combat::Phase;
use gloam_core::seed::Seed;
use gloam_middle::session::{Mode, Screen};
use gloam_middle::text::PileKind;
use gloam_tui::app::{App, ConfirmSel, Hit, LibTab, Overlay};
use gloam_tui::theme;
use gloam_tui::view;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::style::Color;

const W: u16 = 150;
const H: u16 = 40;

fn seed() -> Seed {
    "K7QM-X2PA".parse().unwrap()
}

/// Draw the app and return the screen as text.
fn render_at(app: &mut App, w: u16, h: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..h {
        for x in 0..w {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

fn render(app: &mut App) -> String {
    render_at(app, W, H)
}

fn key(app: &mut App, code: KeyCode) {
    app.handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

fn ch(app: &mut App, c: char) {
    key(app, KeyCode::Char(c));
}

fn mouse(app: &mut App, kind: MouseEventKind, x: u16, y: u16) {
    app.handle_event(&Event::Mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }));
}

fn click(app: &mut App, x: u16, y: u16) {
    mouse(app, MouseEventKind::Down(MouseButton::Left), x, y);
}

/// Center of the region registered for `hit` in the last render.
fn center_of(app: &App, hit: Hit) -> (u16, u16) {
    let r = app
        .hits
        .iter()
        .rev()
        .find(|h| h.hit == hit)
        .unwrap_or_else(|| panic!("no region for {hit:?}"))
        .rect;
    (r.x + r.width / 2, r.y + r.height / 2)
}

fn click_hit(app: &mut App, hit: Hit) {
    let (x, y) = center_of(app, hit);
    click(app, x, y);
}

/// Take the ancient's first boon. A gray card relic leaves a card choice (or a card to pick)
/// waiting; that is not the point of the tests that only want to get to the map.
fn take_first_boon(app: &mut App) {
    key(app, KeyCode::Enter);
    app.session.run.rewards = None;
    app.session.run.innate_pending = 0;
    app.session.picking = None;
}

/// Get through the ancient and into the first fight.
fn into_fight(app: &mut App) {
    key(app, KeyCode::Enter); // ancient: first boon
    app.tick(view::PLANT_MS); // (with animations on, they plant their staff first)
    app.session.run.rewards = None;
    app.session.run.innate_pending = 0;
    app.session.picking = None;
    assert_eq!(app.session.screen(), Screen::Map);
    // Whatever relic the ancient gave stays out of the way of the tests.
    app.session.run.relics.truncate(1);
    key(app, KeyCode::Enter); // first available node
    assert_eq!(app.session.screen(), Screen::Combat);
}

// ---- rendering ----------------------------------------------------------

#[test]
fn too_small_terminals_get_a_message() {
    let mut app = App::new(seed());
    let text = render_at(&mut app, 100, 30);
    assert!(text.contains("Terminal too small"), "{text}");
    assert!(text.contains("150x40"));
    assert!(app.hits.is_empty());
}

#[test]
fn input_is_ignored_while_the_terminal_is_too_small() {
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
fn the_top_bar_shows_the_seed() {
    let mut app = App::new(seed());
    let text = render(&mut app);
    assert!(text.contains("K7QM-X2PA"), "{text}");
    assert!(text.contains("GLOAM"));
    assert!(text.contains(gloam_tui::icons::relic(app.session.run.relics[0])));
}

#[test]
fn the_ancient_screen_lists_the_boons() {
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
fn the_map_shows_nodes_and_registers_the_available_ones() {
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
fn the_combat_screen_shows_everything_you_need() {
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
fn a_full_hand_of_ten_fits_without_overlap() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        let card = ui.combat.hand[0];
        ui.combat.hand = vec![card; 10];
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
fn a_hand_nobody_points_at_rests_low_and_pointing_or_a_key_lifts_a_card() {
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
fn a_lifted_end_card_lets_go_of_the_controls_when_the_pointer_leaves() {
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
fn a_card_still_flying_in_has_no_mouse_area() {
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
fn flying_cards_find_a_hand_card_where_it_is_drawn_and_the_slide_aims_at_its_home() {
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
fn playing_a_card_closes_the_gap_by_sliding_the_rest_to_the_center() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = animated_fight(&[EnemyKind::MireLeech]);
    settle(&mut app);
    set_hand(&mut app, &[CardId::Cut; 5]);
    app.session.combat.as_mut().unwrap().combat.player.energy = 3;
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
fn the_hand_shows_less_of_a_card_the_further_it_is_from_the_selected_one() {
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
fn a_resting_card_shows_its_name_and_the_top_of_its_picture() {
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
fn hovering_a_card_selects_and_lifts_it_and_it_stays_under_the_pointer() {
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
fn a_small_hand_does_not_overlap_and_a_big_one_overlaps_less_around_the_pointer() {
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
fn a_lifted_end_card_covers_the_controls_and_a_click_goes_to_the_card() {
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
fn the_stage_is_31_rows_at_150x40() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    assert_eq!(app.anchors.center.height, 31);
}

#[test]
fn aiming_lowers_the_aimed_card_and_the_ones_beside_it_and_escape_raises_them() {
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
fn aiming_an_incense_lowers_the_hand_too() {
    use gloam_core::card::CardId;
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut; 5]);
    app.session.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Needle);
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

// ---- keyboard -----------------------------------------------------------

#[test]
fn keyboard_plays_a_whole_fight_turn() {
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
fn escape_cancels_targeting() {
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

fn ctrl_c(app: &mut App) {
    app.handle_event(&Event::Key(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    )));
}

#[test]
fn q_asks_before_quitting() {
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

fn no_quit_menu_app() -> App {
    let mut app = menu_app();
    app.set_can_quit(false);
    app
}

#[test]
fn without_quit_the_title_offers_none_and_q_does_nothing() {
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
fn without_quit_a_run_has_only_the_menu_in_the_dialog_options_and_hints() {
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
fn with_quit_the_dialog_options_and_hints_are_unchanged() {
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
fn y_confirms_the_quit() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    ch(&mut app, 'y');
    assert!(app.session.quit);
}

#[test]
fn n_and_escape_cancel_the_quit() {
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
fn enter_picks_the_highlighted_button_which_starts_on_no() {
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
fn ctrl_c_asks_and_a_second_ctrl_c_confirms() {
    let mut app = App::new(seed());
    ctrl_c(&mut app);
    assert!(!app.session.quit && app.confirm_quit);
    ctrl_c(&mut app);
    assert!(app.session.quit);
}

#[test]
fn nothing_else_reacts_while_the_dialog_is_open() {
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
    assert_eq!(app.session.viewer.open, None);
    assert!(app.confirm_quit && !app.session.quit);
}

#[test]
fn the_quit_dialog_works_with_the_mouse() {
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
fn clicking_outside_the_dialog_cancels_it_without_acting() {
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
fn the_dialog_shows_even_on_a_tiny_terminal() {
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
fn the_game_over_quit_entry_needs_no_confirmation() {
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
fn the_deck_overlay_opens_and_closes() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    ch(&mut app, 'd');
    assert_eq!(app.session.viewer.open, Some(Overlay::Deck));
    let text = render(&mut app);
    let title = format!("Your deck ({})", app.session.run.deck.len());
    assert!(text.contains(&title), "{title} missing\n{text}");
    // Cards, not lines, and every one of them: five Cuts are five cards.
    assert!(text.contains("Shroud"), "{text}");
    assert!(text.matches("Cut").count() >= 5, "{text}");
    assert!(!text.contains('×'), "no counts, just the cards\n{text}");
    // Other keys are ignored while it is open.
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.viewer.open, None);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn combat_overlay_shows_the_piles() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'p');
    assert_eq!(app.session.viewer.open, Some(Overlay::Piles));
    let text = render(&mut app);
    assert!(text.contains("Draw pile"), "{text}");
    assert!(text.contains("Discard pile"));
    assert!(text.contains("Exhausted"));
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.viewer.open, None);
}

#[test]
fn map_keys_choose_and_enter_a_node() {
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

// ---- mouse --------------------------------------------------------------

#[test]
fn clicking_a_boon_chooses_it() {
    let mut app = App::new(seed());
    render(&mut app);
    click_hit(&mut app, Hit::Choice(0));
    assert!(app.session.run.offers.is_empty());
    assert_ne!(app.session.screen(), Screen::Ancient);
}

#[test]
fn the_ancient_offers_a_gift_and_two_bargains_that_say_what_they_cost() {
    let mut app = App::new(seed());
    let entries = app.session.entries();
    assert_eq!(entries.len(), 3);
    let text = render(&mut app);
    assert_eq!(text.matches(" Gift ").count(), 1, "{text}");
    assert_eq!(text.matches(" Bargain ").count(), 2, "{text}");
    assert!(text.contains("Lose "), "bargains show their cost\n{text}");
    assert!(entries[0].title.starts_with("[Gift]"));
    assert!(entries[1].title.starts_with("[Bargain]"));
}

#[test]
fn a_card_choice_boon_opens_the_card_rewards_screen() {
    use gloam_core::ancient::{Boon, Cost, Gain};
    let mut app = App::new(seed());
    app.session.run.offers = vec![Boon::bargain(
        Gain::CardChoice(Some(gloam_core::card::CardRarity::Rare)),
        Cost::Gold(75),
    )];
    let deck = app.session.run.deck.len();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Rewards);
    let text = render(&mut app);
    assert!(text.contains("Add a card to your deck"), "{text}");
    key(&mut app, KeyCode::Enter); // opens the picker
    assert_eq!(app.session.run.deck.len(), deck, "nothing is taken yet");
    let text = render(&mut app);
    for c in app
        .session
        .run
        .rewards
        .as_ref()
        .unwrap()
        .cards
        .as_ref()
        .unwrap()
    {
        assert!(
            text.contains(c.def().name),
            "{} missing\n{text}",
            c.def().name
        );
    }
    key(&mut app, KeyCode::Enter); // first card
    assert_eq!(app.session.run.deck.len(), deck + 1);
    assert_eq!(app.session.screen(), Screen::Map, "nothing left to claim");
}

#[test]
fn a_card_choice_boon_can_be_set_aside_and_reopened() {
    use gloam_core::ancient::{Boon, Gain};
    let mut app = App::new(seed());
    app.session.run.offers = vec![Boon::gift(Gain::CardChoice(None))];
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(text.contains("Unclaimed rewards"), "{text}");
    ch(&mut app, 'r');
    assert_eq!(app.session.screen(), Screen::Rewards);
}

#[test]
fn hovering_a_menu_entry_moves_the_cursor() {
    let mut app = App::new(seed());
    render(&mut app);
    let (x, y) = center_of(&app, Hit::Choice(2));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.cursor, 2);
}

#[test]
fn clicking_a_map_node_enters_it() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    render(&mut app);
    click_hit(&mut app, Hit::Node(1));
    assert_eq!(app.session.screen(), Screen::Combat);
    let second = app.session.run.map.start_nodes()[1];
    assert_eq!(app.session.run.position, Some(second));
}

#[test]
fn hovering_a_card_selects_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let (x, y) = center_of(&app, Hit::Card(3));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 3);
}

#[test]
fn clicking_a_card_plays_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        // Make card 0 a Shroud so it needs no target.
        let ui = app.session.combat.as_mut().unwrap();
        ui.combat.hand[0].id = gloam_core::card::CardId::Shroud;
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.player.block, 5);
}

/// Burn a Talon in the first fight, so that it is offering three cards.
fn into_choosing(app: &mut App) -> [CardId; 3] {
    into_fight(app);
    app.session.combat.as_mut().unwrap().combat.incense[0] =
        Some(gloam_core::incense::IncenseId::Talon);
    app.session.combat.as_mut().unwrap().use_incense(0);
    let Phase::Choosing { choices } = app.session.combat.as_ref().unwrap().combat.phase else {
        panic!("not choosing");
    };
    choices
}

#[test]
fn an_offered_card_is_taken_by_key() {
    let mut app = App::new(seed());
    let choices = into_choosing(&mut app);
    let hand = app.session.combat.as_ref().unwrap().combat.hand.len();
    let text = render(&mut app);
    assert!(text.contains("CHOOSE"), "{text}");
    // Nothing else acts, and Esc does nothing.
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'e');
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.hand.len(), hand + 1, "Enter takes the first");
    assert_eq!(ui.combat.hand.last().unwrap().id, choices[0]);
    // Another round: right moves, a number takes.
    let mut app = App::new(seed());
    let choices = into_choosing(&mut app);
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session
            .combat
            .as_ref()
            .unwrap()
            .combat
            .hand
            .last()
            .unwrap()
            .id,
        choices[2]
    );
    let mut app = App::new(seed());
    let choices = into_choosing(&mut app);
    ch(&mut app, '2');
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.hand.last().unwrap().id, choices[1]);
    assert_eq!(ui.combat.phase, Phase::PlayerTurn);
}

#[test]
fn an_offered_card_is_taken_by_click() {
    let mut app = App::new(seed());
    let choices = into_choosing(&mut app);
    let hand = app.session.combat.as_ref().unwrap().combat.hand.len();
    render(&mut app);
    // The hand and the end-turn button do nothing meanwhile.
    click_hit(&mut app, Hit::Card(0));
    click_hit(&mut app, Hit::EndTurn);
    assert!(matches!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::Choosing { .. }
    ));
    click_hit(&mut app, Hit::Offer(1));
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.hand.len(), hand + 1);
    assert_eq!(ui.combat.hand.last().unwrap().id, choices[1]);
}

#[test]
fn clicking_a_card_then_an_enemy_attacks_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        ui.combat.hand[0].id = gloam_core::card::CardId::Cut;
        if ui.combat.enemies.len() < 2 {
            return;
        }
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    render(&mut app);
    let last = app.session.combat.as_ref().unwrap().combat.enemies.len() - 1;
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[last].hp;
    click_hit(&mut app, Hit::Enemy(last));
    let ui = app.session.combat.as_ref().unwrap();
    assert!(ui.targeting.is_none());
    assert!(ui.combat.enemies[last].hp < hp);
}

#[test]
fn right_click_cancels_targeting() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        ui.combat.hand[0].id = gloam_core::card::CardId::Cut;
        if ui.combat.enemies.len() < 2 {
            return;
        }
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    mouse(&mut app, MouseEventKind::Down(MouseButton::Right), 5, 5);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_none());
}

// ---- the Cancel button and the "Confirm cards" option ---------------------------

/// A fight with `cards` in hand and "Confirm cards" as given.
fn confirm_fight(confirm: bool, cards: &[gloam_core::card::CardId]) -> App {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, cards);
    if confirm {
        let _ = app
            .session
            .apply(gloam_middle::command::Command::StepSetting(2));
    }
    render(&mut app);
    app
}

fn hand_len(app: &App) -> usize {
    app.session.combat.as_ref().unwrap().combat.hand.len()
}

fn confirming(app: &App) -> Option<usize> {
    app.session.combat.as_ref().unwrap().confirming
}

#[test]
fn with_confirm_cards_off_a_click_plays_the_card_at_once() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(false, &[CardId::Shroud, CardId::Shroud]);
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(hand_len(&app), 1);
    assert_eq!(confirming(&app), None);
    render(&mut app);
    assert!(!app.hits.iter().any(|h| h.hit == Hit::Cancel));
}

#[test]
fn with_confirm_cards_on_a_click_arms_the_card_and_a_second_click_plays_it() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud, CardId::Shroud]);
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(hand_len(&app), 2, "not played yet");
    assert_eq!(confirming(&app), Some(0));
    let text = render(&mut app);
    assert!(text.contains("Confirm to play this card"), "{text}");
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(hand_len(&app), 1);
    assert_eq!(confirming(&app), None);
}

#[test]
fn a_card_that_waits_is_played_by_enter_or_space_or_the_message() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud; 3]);
    key(&mut app, KeyCode::Enter);
    assert_eq!(confirming(&app), Some(0));
    assert_eq!(hand_len(&app), 3);
    key(&mut app, KeyCode::Enter);
    assert_eq!(hand_len(&app), 2);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Char(' '));
    assert_eq!(hand_len(&app), 1);
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    render(&mut app);
    click_hit(&mut app, Hit::Message);
    assert_eq!(hand_len(&app), 0);
}

#[test]
fn escape_and_right_click_put_a_waiting_card_back() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud, CardId::Shroud]);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Esc);
    assert_eq!(confirming(&app), None);
    assert_eq!(hand_len(&app), 2);
    key(&mut app, KeyCode::Enter);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Right), 5, 5);
    assert_eq!(confirming(&app), None);
    assert_eq!(hand_len(&app), 2);
}

#[test]
fn the_cancel_button_shows_while_a_card_waits_and_puts_it_back() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud, CardId::Shroud]);
    assert!(
        !app.hits.iter().any(|h| h.hit == Hit::Cancel),
        "nothing yet"
    );
    click_hit(&mut app, Hit::Card(0));
    let text = render(&mut app);
    assert!(text.contains("Cancel"), "{text}");
    let at = app.hits.iter().find(|h| h.hit == Hit::Cancel).unwrap().rect;
    assert_eq!(at.y, 0, "in the top bar");
    for other in [Hit::MapButton, Hit::Deck, Hit::Options, Hit::Log] {
        let r = app.hits.iter().find(|h| h.hit == other).unwrap().rect;
        assert!(r.x >= at.right() || r.right() <= at.x, "{other:?} overlaps");
    }
    click_hit(&mut app, Hit::Cancel);
    assert_eq!(confirming(&app), None);
    assert_eq!(hand_len(&app), 2, "the card stays in the hand");
    render(&mut app);
    assert!(
        !app.hits.iter().any(|h| h.hit == Hit::Cancel),
        "hidden again"
    );
}

#[test]
fn the_cancel_button_shows_while_aiming_and_stops_it() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::MireLeech, EnemyKind::MireLeech]);
    set_hand(&mut app, &[CardId::Cut, CardId::Cut]);
    render(&mut app);
    assert!(!app.hits.iter().any(|h| h.hit == Hit::Cancel));
    click_hit(&mut app, Hit::Card(0));
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_none());
    assert_eq!(hand_len(&app), 2);
}

#[test]
fn the_cancel_button_closes_a_viewer_the_options_and_the_quit_question() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'd');
    assert!(app.session.viewer.open.is_some());
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert!(app.session.viewer.open.is_none());
    ch(&mut app, 'o');
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert!(app.options.is_none());
    ch(&mut app, 'q');
    assert!(app.confirm_quit);
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert!(!app.confirm_quit);
    render(&mut app);
    assert!(!app.hits.iter().any(|h| h.hit == Hit::Cancel));
}

#[test]
fn the_options_menu_toggles_confirm_cards() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'o');
    let text = render(&mut app);
    assert!(text.contains("Confirm cards"), "{text}");
    assert_eq!(app.session.options.value(2), "Off");
    click_hit(&mut app, Hit::OptRow(2));
    assert_eq!(app.session.options.value(2), "On");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.options.value(2), "Off");
}

#[test]
fn clicking_end_turn_ends_the_turn() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    click_hit(&mut app, Hit::EndTurn);
    assert_eq!(app.session.combat.as_ref().unwrap().combat.turn, 2);
}

#[test]
fn the_scroll_wheel_moves_the_selection() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    mouse(&mut app, MouseEventKind::ScrollDown, 10, 10);
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 1);
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    assert_eq!(app.session.combat.as_ref().unwrap().selected, 0);
}

#[test]
fn the_scroll_wheel_moves_the_options_row() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.options = Some(0);
    mouse(&mut app, MouseEventKind::ScrollDown, 10, 10);
    assert_eq!(app.options, Some(1));
    mouse(&mut app, MouseEventKind::ScrollDown, 10, 10);
    assert_eq!(app.options, Some(2));
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    assert_eq!(app.options, Some(1));
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    assert_eq!(app.options, Some(0));
}

#[test]
fn the_scroll_wheel_moves_the_incense_menu_row() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Needle);
    key(&mut app, KeyCode::F(1));
    assert_eq!(app.incense_menu.map(|m| m.sel), Some(0));
    mouse(&mut app, MouseEventKind::ScrollDown, 10, 10);
    assert_eq!(app.incense_menu.map(|m| m.sel), Some(1));
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 10);
    assert_eq!(app.incense_menu.map(|m| m.sel), Some(0));
}

#[test]
fn clicks_on_nothing_do_nothing() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let turn = app.session.combat.as_ref().unwrap().combat.turn;
    click(&mut app, 0, 0);
    click(&mut app, W - 1, H - 1);
    assert_eq!(app.session.combat.as_ref().unwrap().combat.turn, turn);
}

// ---- whole runs ---------------------------------------------------------

/// Press whatever keys make progress. Returns false when the run is over.
fn bot_step(app: &mut App) -> bool {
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
fn a_bot_can_play_through_fights_rewards_rests_and_shops() {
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
fn every_screen_renders_at_the_minimum_size() {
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
fn losing_shows_the_game_over_screen_with_the_seed() {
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

struct Rng(u64);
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

fn random_event(rng: &mut Rng) -> Event {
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
fn random_input_never_panics() {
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
fn rendering_odd_sizes_never_panics() {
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

// ---- round 2: previews, colors, deck vs piles, rewards, map ---------------

fn render_buf(app: &mut App) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    terminal.backend().buffer().clone()
}

#[test]
fn the_biome_backdrops_are_dim_and_fade_above_the_hand() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let mut palettes = Vec::new();
    for act in 1..=3 {
        app.session.run.act = act;
        let buffer = render_buf(&mut app);
        let edge = buffer[(8, 13)].bg;
        let Color::Rgb(r, g, b) = edge else {
            panic!("act {act} is missing its backdrop");
        };
        assert!((1..=72).contains(&r.max(g).max(b)), "act {act}: {edge:?}");
        palettes.push(edge);
        for y in 25..H {
            assert_eq!(buffer[(0, y)].bg, Color::Rgb(0, 0, 0), "row {y}");
        }
    }
    assert_ne!(palettes[0], palettes[1]);
    assert_ne!(palettes[1], palettes[2]);
    assert_ne!(palettes[0], palettes[2]);
}

#[test]
fn biome_backdrops_move_without_animating_the_bottom_controls() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let side = |buffer: &Buffer| {
        (8..21)
            .flat_map(|y| (2..27).map(move |x| buffer[(x, y)].bg))
            .collect::<Vec<_>>()
    };
    for act in 1..=3 {
        app.session.run.act = act;
        app.set_anim_speed(AnimSpeed::Off);
        let still = render_buf(&mut app);
        app.tick(4_000);
        assert_eq!(side(&still), side(&render_buf(&mut app)));

        app.set_anim_speed(AnimSpeed::Normal);
        let before = render_buf(&mut app);
        app.tick(4_000);
        let after = render_buf(&mut app);
        assert_ne!(side(&before), side(&after), "act {act}");
        let bottom = usize::from(25 * W);
        assert_eq!(&before.content()[bottom..], &after.content()[bottom..]);
    }
}

/// How many cells show `symbol` in `color`.
fn count_fg(buf: &Buffer, symbol: &str, color: Color) -> usize {
    (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .filter(|&(x, y)| buf[(x, y)].symbol() == symbol && buf[(x, y)].fg == color)
        .count()
}

fn set_hand(app: &mut App, cards: &[gloam_core::card::CardId]) {
    let ui = app.session.combat.as_mut().unwrap();
    ui.combat.hand = cards
        .iter()
        .enumerate()
        .map(|(i, &id)| gloam_core::card::Card {
            uid: 900 + i as u32,
            id,
            upgraded: false,
        })
        .collect();
    ui.select(0);
}

/// Leave only enemy 0 alive.
fn only_first_enemy(app: &mut App) {
    let ui = app.session.combat.as_mut().unwrap();
    for e in ui.combat.enemies.iter_mut().skip(1) {
        e.hp = 0;
    }
}

#[test]
fn a_single_enemy_still_has_to_be_chosen() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    only_first_enemy(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert!(ui.targeting.is_some(), "attacks always ask for a target");
    assert_eq!(ui.combat.enemies[0].hp, hp);
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().combat.enemies[0].hp < hp);
}

#[test]
fn clicking_a_card_then_the_only_enemy_attacks_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    only_first_enemy(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    render(&mut app);
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    click_hit(&mut app, Hit::Enemy(0));
    assert!(app.session.combat.as_ref().unwrap().combat.enemies[0].hp < hp);
}

#[test]
fn hovering_a_vulnerable_enemy_shows_the_real_damage_in_green() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    only_first_enemy(&mut app);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 40;
    app.session.combat.as_mut().unwrap().combat.enemies[0]
        .statuses
        .add(gloam_core::status::Status::Vulnerable, 1);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);

    // Not aiming yet: the card shows its printed damage, no preview.
    let text = render(&mut app);
    assert!(!text.contains("Takes "), "{text}");
    assert!(text.contains("Deal 6"), "{text}");

    key(&mut app, KeyCode::Enter); // aim
    let text = render(&mut app);
    assert!(text.contains("Takes 9"), "{text}");
    assert!(text.contains("Deal 9"), "the card agrees\n{text}");
    let buf = render_buf(&mut app);
    assert!(
        count_fg(&buf, "9", theme::GOOD) >= 2,
        "the preview and the card's number are green"
    );

    // It really does 9.
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.enemies[0].hp,
        hp - 9
    );
}

#[test]
fn hovering_an_enemy_with_the_mouse_updates_the_preview() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        if ui.combat.enemies.len() < 2 {
            return;
        }
        ui.combat.enemies[1]
            .statuses
            .add(gloam_core::status::Status::Vulnerable, 1);
    }
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    let text = render(&mut app);
    assert!(text.contains("Takes 6"), "{text}");
    let (x, y) = center_of(&app, Hit::Enemy(1));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    let text = render(&mut app);
    assert!(text.contains("Takes 9"), "{text}");
    assert!(
        !text.contains("Takes 6"),
        "only the hovered enemy previews\n{text}"
    );
}

#[test]
fn a_weakened_attacker_shows_red_and_a_strong_one_green() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);

    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(gloam_core::status::Status::Strength, 2);
    let text = render(&mut app);
    assert!(text.contains("Deal 8"), "{text}");
    let buf = render_buf(&mut app);
    assert_eq!(count_fg(&buf, "8", theme::GOOD), 1);

    let ui = app.session.combat.as_mut().unwrap();
    ui.combat
        .player
        .statuses
        .add(gloam_core::status::Status::Strength, -2);
    ui.combat
        .player
        .statuses
        .add(gloam_core::status::Status::Weak, 1);
    let text = render(&mut app);
    assert!(text.contains("Deal 4"), "{text}");
    let buf = render_buf(&mut app);
    assert_eq!(count_fg(&buf, "4", theme::BAD), 1);
}

#[test]
fn block_numbers_follow_dexterity_and_frail() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Shroud]);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(gloam_core::status::Status::Dexterity, 2);
    let text = render(&mut app);
    assert!(text.contains("Gain 7"), "{text}");
    let buf = render_buf(&mut app);
    assert!(count_fg(&buf, "7", theme::GOOD) >= 1);
}

#[test]
fn area_attacks_say_they_hit_all_enemies() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Gale]);
    let text = render(&mut app);
    // The words may wrap onto two rows of the card.
    assert!(text.contains("ALL") && text.contains("enemies"), "{text}");
}

#[test]
fn deck_and_piles_have_separate_keys() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let deck_len = app.session.run.deck.len();

    ch(&mut app, 'd');
    assert_eq!(app.session.viewer.open, Some(Overlay::Deck));
    let text = render(&mut app);
    assert!(text.contains(&format!("Your deck ({deck_len})")), "{text}");
    assert!(!text.contains("Draw pile"), "{text}");
    key(&mut app, KeyCode::Esc);

    ch(&mut app, 'p');
    assert_eq!(app.session.viewer.open, Some(Overlay::Piles));
    let text = render(&mut app);
    assert!(text.contains("Draw pile"), "{text}");
    assert!(!text.contains("Your deck"), "{text}");
    // p toggles it closed again.
    ch(&mut app, 'p');
    assert_eq!(app.session.viewer.open, None);
}

#[test]
fn piles_only_exist_in_combat() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'p');
    assert_eq!(app.session.viewer.open, None);
}

#[test]
fn the_pile_and_deck_counts_are_clickable() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    click_hit(&mut app, Hit::Pile(PileKind::Draw));
    assert_eq!(app.session.viewer.open, Some(Overlay::Piles));
    click(&mut app, 2, 0); // away from the cards closes it
    assert_eq!(app.session.viewer.open, None);
    render(&mut app);
    click_hit(&mut app, Hit::Deck);
    assert_eq!(app.session.viewer.open, Some(Overlay::Deck));
}

#[test]
fn a_pile_opens_on_the_tab_that_was_clicked() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    for (kind, tab) in [
        (PileKind::Draw, 0),
        (PileKind::Discard, 1),
        (PileKind::Exhaust, 2),
    ] {
        render(&mut app);
        if !app.hits.iter().any(|h| h.hit == Hit::Pile(kind)) {
            continue; // the exhaust pile only shows once it has cards
        }
        click_hit(&mut app, Hit::Pile(kind));
        assert_eq!(app.session.viewer.open, Some(Overlay::Piles));
        assert_eq!(app.session.viewer.tab, tab, "{kind:?}");
        click(&mut app, 2, 0);
    }
}

#[test]
fn the_end_turn_button_is_big() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("End Turn"), "{text}");
    let r = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::EndTurn)
        .expect("end turn region")
        .rect;
    assert_eq!(r.height, 3, "{r:?}");
    assert!(
        r.width >= 10 && r.width <= 14,
        "narrower than it was: {r:?}"
    );
    assert!(r.right() <= W && r.bottom() <= H);
    // It is drawn with the round edging, and says only what it does.
    let rows: Vec<&str> = text.lines().collect();
    assert!(rows[r.y as usize].contains('🯮'), "{}", rows[r.y as usize]);
    let middle = rows[r.y as usize + 1];
    assert!(
        middle.contains("End Turn") && !middle.contains("(e)"),
        "{middle}"
    );
}

#[test]
fn the_controls_row_holds_draw_energy_and_the_piles_with_no_words() {
    use gloam_tui::icons;
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    let a = &app.anchors;
    // One row, three tall, for all of them.
    assert_eq!(a.draw_pile.y, a.discard_pile.y);
    assert_eq!(a.draw_pile.height, 3);
    assert!(a.draw_pile.x < 3, "{:?}", a.draw_pile);
    let end = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::EndTurn)
        .unwrap()
        .rect;
    assert!(a.discard_pile.right() < end.x);
    let energy = app.hits.iter().find(|h| h.hit == Hit::Energy).unwrap().rect;
    assert_eq!((energy.width, energy.height), (5, 3));
    assert!(energy.x >= a.draw_pile.right() && energy.y == a.draw_pile.y);
    let rows: Vec<&str> = text.lines().collect();
    assert!(rows[energy.y as usize + 1].contains("3/3"));
    let row = rows[a.draw_pile.y as usize..a.draw_pile.bottom() as usize].join("\n");
    for word in ["Draw", "Discard", "Energy", "Exhaust"] {
        assert!(!row.contains(word), "{word} is not written\n{row}");
    }
    let draw = app.session.combat.as_ref().unwrap().combat.draw.len();
    assert!(text.contains(&format!("{} {draw}", icons::DRAW)), "{text}");
}

#[test]
fn spent_energy_dims_its_box() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let energy = app.hits.iter().find(|h| h.hit == Hit::Energy).unwrap().rect;
    assert_ne!(fg_at(&mut app, energy.x, energy.y), theme::DIM);
    app.session.combat.as_mut().unwrap().combat.player.energy = 0;
    assert_eq!(fg_at(&mut app, energy.x, energy.y), theme::DIM);
}

#[test]
fn two_digit_energy_widens_its_box() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.player.energy = 10;
    let text = render(&mut app);
    let energy = app.hits.iter().find(|h| h.hit == Hit::Energy).unwrap().rect;
    assert_eq!(energy.width, 6);
    assert!(text.contains("10/3"), "{text}");
}

#[test]
fn a_taller_terminal_gives_its_extra_rows_to_the_stage() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    let stage = app.anchors.center.height;
    let mut tall = Terminal::new(TestBackend::new(W, H + 10)).unwrap();
    tall.draw(|f| view::draw(&mut app, f)).unwrap();
    assert_eq!(app.anchors.center.height, stage + 10);
    // The controls row stays under the stage.
    assert_eq!(app.anchors.draw_pile.y, app.anchors.center.bottom());
}

#[test]
fn the_haunter_looks_spooky() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("╲─◉╲"), "brow missing\n{text}");
    assert!(text.contains("╲────╯"), "muzzle missing\n{text}");
    let buf = render_buf(&mut app);
    let eye = gloam_tui::widgets::player_part_color(Character::Haunter, 'E');
    assert_eq!(count_fg(&buf, "◉", eye), 1, "one eye, seen from the side");
    let tatters = gloam_tui::widgets::player_part_color(Character::Haunter, 'T');
    assert!(count_fg(&buf, "·", tatters) >= 1, "wisps at the cloak hem");
}

#[test]
fn both_characters_are_drawn_in_many_colours_in_a_fight() {
    use gloam_tui::widgets::{Tone, player_lines};
    for who in Character::ALL {
        let mut app = App::new(seed());
        app.session.run = gloam_core::run::Run::with_character(seed(), who);
        // The ancient, then perhaps a card to take, then the map and the first room.
        for _ in 0..4 {
            if app.session.screen() == Screen::Map {
                break;
            }
            key(&mut app, KeyCode::Enter);
        }
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.session.screen(), Screen::Combat);
        let buf = render_buf(&mut app);
        let screen: std::collections::HashSet<String> = (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .filter(|&(x, y)| buf[(x, y)].symbol() != " ")
            .map(|(x, y)| format!("{:?}", buf[(x, y)].fg))
            .collect();
        let figure: std::collections::HashSet<String> = player_lines(who, Tone::Normal)
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| format!("{:?}", s.style.fg.unwrap())))
            .collect();
        assert!(figure.len() >= 5, "{who:?}: only {figure:?}");
        for c in &figure {
            assert!(screen.contains(c), "{who:?}: {c} is not on the screen");
        }
    }
}

#[test]
fn a_hit_flashes_the_whole_figure_one_colour_and_the_unchosen_are_dim() {
    use gloam_tui::widgets::{Tone, player_lines};
    let colours = |who, tone| -> std::collections::HashSet<String> {
        player_lines(who, tone)
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| format!("{:?}", s.style.fg)))
            .collect()
    };
    for who in Character::ALL {
        let flash = Color::Rgb(255, 0, 0);
        assert_eq!(colours(who, Tone::Flash(flash)).len(), 1, "{who:?}");
        let (dim, lit) = (colours(who, Tone::Dim), colours(who, Tone::Normal));
        assert!(dim.is_disjoint(&lit), "{who:?}: dimmed is not different");
    }
}

#[test]
fn the_map_uses_box_drawing_for_its_lines() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    let text = render(&mut app);
    // Only the map block (left of the side panel, below the top bar).
    let map: String = text
        .lines()
        .skip(1)
        .map(|l| l.chars().take(62).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    for bad in ['/', '\\', '|', '[', ']'] {
        assert!(!map.contains(bad), "ASCII {bad:?} on the map\n{map}");
    }
    assert!(map.contains('│'), "{map}");
    assert!(
        map.contains('┌') || map.contains('┐') || map.contains('└') || map.contains('┘'),
        "{map}"
    );
    // The act's own boss, drawn from its icon.
    let (cells, _) = gloam_tui::art::boss_icon(app.session.run.act_boss()).unwrap();
    assert!(map.contains(cells), "boss icon {cells:?}\n{map}");
}

#[test]
fn the_boss_is_a_wide_icon_and_the_ancient_stands_at_the_foot_of_the_map() {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    let text = render(&mut app);
    let boss = app.session.run.map.boss();
    let region = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::MapNode(boss))
        .expect("the boss can be pointed at")
        .rect;
    assert_eq!((region.width, region.height), (7, 1));

    // The emblem is whole, inside the frame, and linked to the first rooms.
    let rows: Vec<&str> = text.lines().take(40).collect();
    let emblem = gloam_tui::art::emblem(app.session.run.ancient);
    let top = emblem[0].0.trim();
    let at = rows
        .iter()
        .position(|r| r.chars().take(62).collect::<String>().contains(top))
        .unwrap_or_else(|| panic!("no emblem\n{text}"));
    // Five rows, the last just above the frame.
    assert_eq!(at, 34, "the emblem fills the last rows");
    for (i, (cells, _)) in emblem.iter().enumerate() {
        let row: String = rows[at + i].chars().take(62).collect();
        assert!(row.contains(cells.trim()), "emblem row {i}: {row}");
    }
    // A line runs up from it to the first rooms.
    let link: String = rows[33].chars().take(62).collect();
    assert!(
        link.contains('┴') || link.contains('│') || link.contains('┬'),
        "{link}"
    );
    // The map's frame closes on the last row of the screen.
    assert!(rows[39].starts_with('╰'), "{}", rows[39]);
}

#[test]
fn the_top_bar_shows_the_icon_of_the_room_you_are_in() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    let before = render(&mut app).lines().next().unwrap().to_string();
    assert!(before.contains("Floor 0/15"), "{before}");
    assert!(before.contains("Floor 0/15  │"), "no room yet: {before}");
    let start = app.session.run.map.start_nodes()[0];
    app.session.run.position = Some(start);
    let kind = app.session.run.map.node(start).kind;
    let after = render(&mut app).lines().next().unwrap().to_string();
    let icon = gloam_tui::icons::room(kind);
    assert!(after.contains(&format!("Floor 1/15  {icon}")), "{after}");
}

fn win_the_fight(app: &mut App) {
    app.session.combat.as_mut().unwrap().combat.phase = Phase::Won;
    key(app, KeyCode::Enter);
}

#[test]
fn skipped_rewards_can_be_reopened_from_the_map() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    assert_eq!(app.session.screen(), Screen::Rewards);
    let gold_before = app.session.run.gold;

    // "Skip": continue to the map without taking anything.
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Map);
    assert!(app.session.run.rewards.is_some(), "nothing is lost yet");
    let text = render(&mut app);
    assert!(text.contains("Unclaimed rewards"), "{text}");
    assert!(text.contains("[r]"), "{text}");

    // Go back and take the gold.
    ch(&mut app, 'r');
    assert_eq!(app.session.screen(), Screen::Rewards);
    key(&mut app, KeyCode::Enter); // first entry is the gold
    assert!(app.session.run.gold > gold_before);
    assert_eq!(
        app.session.screen(),
        Screen::Rewards,
        "cards are still on offer"
    );

    // Leave again; the hint is still there for the cards.
    key(&mut app, KeyCode::Esc);
    let text = render(&mut app);
    assert!(text.contains("Unclaimed rewards"), "{text}");
    assert!(text.contains("a card"), "{text}");
    assert!(!text.contains("gold,"), "gold is already taken\n{text}");
}

#[test]
fn the_spoils_are_a_short_list_with_icons_and_the_way_out_at_the_bottom() {
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let text = render(&mut app);
    let titles: Vec<String> = app
        .session
        .entries()
        .iter()
        .map(|e| e.full_title(&gloam_tui::icons::entry_icon))
        .collect();
    assert!(titles[0].starts_with(gloam_tui::icons::GOLD), "{titles:?}");
    assert!(
        titles[1].starts_with(gloam_tui::icons::DECK) && titles[1].contains("Add a card"),
        "{titles:?}"
    );
    assert!(text.contains("Add a card to your deck"), "{text}");
    // The cards themselves are not on the screen until you ask.
    for c in app
        .session
        .run
        .rewards
        .as_ref()
        .unwrap()
        .cards
        .as_ref()
        .unwrap()
    {
        assert!(
            !text.contains(c.def().name),
            "{} showing\n{text}",
            c.def().name
        );
    }
    // Whatever is on offer, Continue is last, on the bottom row of the window.
    let n = app.session.entries().len();
    assert_eq!(app.session.entries()[n - 1].choice, Command::Proceed);
    let y = |i: usize| {
        app.hits
            .iter()
            .find(|h| h.hit == Hit::Choice(i))
            .map(|h| h.rect.y)
            .unwrap()
    };
    assert!(
        y(n - 1) > y(n - 2) + 3,
        "pinned to the bottom, not just below the rest"
    );
}

#[test]
fn choosing_a_card_opens_a_picker_that_can_be_closed() {
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let deck = app.session.run.deck.len();
    let names: Vec<&str> = app
        .session
        .run
        .rewards
        .as_ref()
        .unwrap()
        .cards
        .as_ref()
        .unwrap()
        .iter()
        .map(|c| c.def().name)
        .collect();
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    assert!(app.session.cards_open());
    let text = render(&mut app);
    assert!(text.contains("Choose a card"), "{text}");
    for n in &names {
        assert!(text.contains(n), "{n} missing\n{text}");
    }
    let choices: Vec<Command> = app.session.entries().iter().map(|e| e.choice).collect();
    assert_eq!(choices.last(), Some(&Command::CloseCards));
    // Esc closes it with nothing taken, back on the way in.
    key(&mut app, KeyCode::Esc);
    assert!(!app.session.cards_open());
    assert_eq!(app.session.screen(), Screen::Rewards);
    assert_eq!(app.session.run.deck.len(), deck);
    assert_eq!(
        app.session.entries()[app.cursor].choice,
        Command::RewardCards
    );
    assert!(!render(&mut app).contains("Choose a card"));
    // So does its Back entry.
    key(&mut app, KeyCode::Enter);
    let back = app.session.entries().len() - 1;
    render(&mut app);
    click_hit(&mut app, Hit::Choice(back));
    assert!(!app.session.cards_open());
    // And taking a card closes it too, and spends the offer.
    app.cursor = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardCards)
        .unwrap();
    key(&mut app, KeyCode::Enter);
    assert!(app.session.cards_open());
    key(&mut app, KeyCode::Enter);
    assert!(!app.session.cards_open());
    assert_eq!(app.session.run.deck.len(), deck + 1);
    assert!(
        app.session
            .run
            .rewards
            .as_ref()
            .is_none_or(|r| r.cards.is_none()),
        "the cards are gone"
    );
}

#[test]
fn the_scribe_adds_a_gold_choice_beside_the_card_choice() {
    use gloam_core::relic::RelicId;
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let plain: Vec<Command> = app.session.entries().iter().map(|e| e.choice).collect();
    assert!(!plain.contains(&Command::RewardGoldInstead));
    app.session.run.gain_relic(RelicId::ThriftyScribe);
    let with: Vec<Command> = app.session.entries().iter().map(|e| e.choice).collect();
    assert!(with.contains(&Command::RewardGoldInstead));
    let text = render(&mut app);
    assert!(text.contains("25 gold instead of a card"), "{text}");
    let (gold, deck) = (app.session.run.gold, app.session.run.deck.len());
    app.cursor = with
        .iter()
        .position(|c| *c == Command::RewardGoldInstead)
        .unwrap();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, gold + 25);
    assert_eq!(app.session.run.deck.len(), deck);
    assert!(
        app.session
            .run
            .rewards
            .as_ref()
            .is_none_or(|r| r.cards.is_none()),
        "the cards are gone"
    );
}

// ---- incense ----------------------------------------------------------

#[test]
fn the_top_bar_has_three_empty_incense_slots_and_the_seed_sits_under_the_version() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    let mut rows = text.lines();
    let bar = rows.next().unwrap();
    assert!(bar.contains("◌ ◌ ◌"), "{bar}");
    assert!(!bar.contains("Seed"), "the seed has left the bar: {bar}");
    // The seed is two rows down at the right, under the version.
    let seed_row = text.lines().nth(2).unwrap();
    assert!(
        seed_row.trim_end().ends_with(&seed().to_string()),
        "{seed_row}"
    );
}

#[test]
fn a_held_incense_shows_its_icon_and_a_free_slot_stays_dashed() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[1] = Some(IncenseId::Needle);
    let text = render(&mut app);
    let bar = text.lines().next().unwrap();
    assert!(
        bar.contains(gloam_tui::icons::incense(IncenseId::Needle)),
        "{bar}"
    );
    assert_eq!(bar.matches('◌').count(), 2, "{bar}");
}

#[test]
fn clicking_an_incense_opens_its_menu_and_burning_it_uses_it_up() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Stone);
    render(&mut app);
    click_hit(&mut app, Hit::Incense(0));
    assert!(app.incense_menu.is_some());
    let text = render(&mut app);
    assert!(text.contains("Stone Incense") && text.contains("Burn: gain 14 Block."));
    assert!(text.contains("Burn") && text.contains("Discard") && text.contains("Back"));
    // Burn is the first row.
    key(&mut app, KeyCode::Enter);
    assert!(app.incense_menu.is_none());
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.player.block, 14);
    assert_eq!(ui.combat.incense[0], None);
    assert!(
        render(&mut app)
            .lines()
            .next()
            .unwrap()
            .matches('◌')
            .count()
            == 3
    );
}

#[test]
fn throwing_an_incense_asks_for_a_target_first() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[2] = Some(IncenseId::Needle);
    let hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    key(&mut app, KeyCode::F(3));
    assert!(app.incense_menu.is_some());
    let rows: Vec<String> = app
        .incense_rows(2)
        .into_iter()
        .map(|(_, label, _)| label)
        .collect();
    assert_eq!(rows, vec!["Throw", "Discard", "Back"]);
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.targeting.map(|t| t.incense), Some(Some(2)));
    assert_eq!(ui.combat.enemies[0].hp, hp, "nothing is spent until aimed");
    assert!(render(&mut app).contains("THROWING"));
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert!(ui.targeting.is_none());
    assert_eq!(ui.combat.incense[2], None);
    assert!(ui.combat.enemies[0].hp < hp || ui.combat.is_over());
}

#[test]
fn escape_stops_aiming_an_incense_and_keeps_it() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[0] = Some(IncenseId::Needle);
    key(&mut app, KeyCode::F(1));
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    key(&mut app, KeyCode::Esc);
    let ui = app.session.combat.as_ref().unwrap();
    assert!(ui.targeting.is_none());
    assert_eq!(ui.combat.incense[0], Some(IncenseId::Needle));
}

#[test]
fn each_incense_has_its_own_icon_color_and_none_is_the_names() {
    use gloam_core::incense::IncenseId;
    let mut seen = Vec::new();
    for id in IncenseId::ALL {
        let color = theme::incense_color(id);
        assert!(!seen.contains(&color), "{id:?} shares a color");
        assert_ne!(color, theme::INCENSE);
        seen.push(color);
    }
    assert_ne!(theme::INCENSE, theme::ACCENT, "not a relic's color");
}

#[test]
fn a_reward_incense_has_a_colored_icon_and_a_name_in_the_incense_color() {
    use gloam_core::incense::IncenseId;
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    app.session.run.rewards.as_mut().unwrap().incense = Some(IncenseId::Venom);
    // Park the cursor elsewhere so the incense row is not highlighted.
    app.cursor = 0;
    let text = render(&mut app);
    let (x, y) = text
        .lines()
        .enumerate()
        .find_map(|(y, l)| {
            l.find(gloam_tui::icons::incense(IncenseId::Venom))
                .map(|b| (l[..b].chars().count() as u16, y as u16))
        })
        .unwrap();
    let at = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardIncense)
        .unwrap();
    assert_ne!(app.cursor, at);
    assert_eq!(
        fg_at(&mut app, x, y),
        theme::incense_color(IncenseId::Venom)
    );
    assert_eq!(fg_at(&mut app, x + 2, y), theme::INCENSE);
}

#[test]
fn an_empty_slot_has_no_menu() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    key(&mut app, KeyCode::F(1));
    assert!(app.incense_menu.is_none());
}

#[test]
fn discarding_in_a_fight_goes_through_the_fight() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session.combat.as_mut().unwrap().combat.incense[1] = Some(IncenseId::Venom);
    key(&mut app, KeyCode::F(2));
    key(&mut app, KeyCode::Char('d'));
    assert!(app.incense_menu.is_none());
    assert_eq!(app.session.combat.as_ref().unwrap().combat.incense[1], None);
}

#[test]
fn between_fights_an_incense_can_only_be_discarded() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    key(&mut app, KeyCode::Esc);
    app.session.run.gain_incense(IncenseId::Stone).unwrap();
    // The map, no fight: Burn is not on offer.
    assert!(app.session.combat.is_none());
    let rows: Vec<String> = app
        .incense_rows(0)
        .into_iter()
        .map(|(_, label, _)| label)
        .collect();
    assert_eq!(rows, vec!["Discard", "Back"]);
    key(&mut app, KeyCode::F(1));
    assert!(app.incense_menu.is_some());
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.incense[0], None);
}

#[test]
fn a_dropped_incense_is_a_reward_and_needs_a_free_slot() {
    use gloam_core::incense::IncenseId;
    use gloam_middle::command::Command;
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    for id in [IncenseId::Stone, IncenseId::Life, IncenseId::Hex] {
        app.session.run.gain_incense(id).unwrap();
    }
    app.session.run.rewards.as_mut().unwrap().incense = Some(IncenseId::Venom);
    let text = render(&mut app);
    assert!(text.contains("Venom Incense"), "{text}");
    assert!(text.contains("Your incense is full"), "{text}");
    let at = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardIncense)
        .unwrap();
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    assert!(
        app.session
            .notice
            .as_deref()
            .unwrap()
            .contains("incense is full")
    );
    assert_eq!(
        app.session.run.rewards.as_ref().unwrap().incense,
        Some(IncenseId::Venom)
    );
    // Discard one (the first slot), then take it.
    app.session.run.discard_incense(0).unwrap();
    assert_eq!(app.session.screen(), Screen::Rewards);
    app.cursor = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardIncense)
        .unwrap();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.incense[0], Some(IncenseId::Venom));
}

#[test]
fn rewards_have_no_separate_skip_button() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let text = render(&mut app);
    assert!(!text.contains("Skip"), "{text}");
    assert!(text.contains("Continue to the map"), "{text}");
}

#[test]
fn the_rewards_hint_is_clickable() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    key(&mut app, KeyCode::Esc);
    render(&mut app);
    click_hit(&mut app, Hit::Rewards);
    assert_eq!(app.session.screen(), Screen::Rewards);
}

#[test]
fn continuing_is_also_a_menu_entry_and_a_click() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("Continue to the map"), "{text}");
    let last = app.session.entries().len() - 1;
    click_hit(&mut app, Hit::Choice(last));
    assert_eq!(app.session.screen(), Screen::Map);
    assert!(app.session.run.rewards.is_some());
}

#[test]
fn entering_the_next_room_forfeits_what_you_skipped() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    key(&mut app, KeyCode::Esc);
    assert!(app.session.run.rewards.is_some());
    key(&mut app, KeyCode::Enter); // next node
    assert!(app.session.run.rewards.is_none());
    // Back out of that fight's screen: 'r' has nothing to reopen.
    assert_ne!(app.session.screen(), Screen::Rewards);
    assert!(!app.session.rewards_open);
}

#[test]
fn claiming_everything_returns_to_the_map_by_itself() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    app.session.run.claim_gold().unwrap();
    app.session.run.skip_cards().unwrap();
    // Nothing is left, so even with the screen "open" we land on the map.
    key(&mut app, KeyCode::Down);
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(!text.contains("Unclaimed rewards"), "{text}");
}

// ---- main menu and library ----------------------------------------------

fn menu_app() -> App {
    App::main_menu(seed())
}

fn type_text(app: &mut App, text: &str) {
    text.chars().for_each(|c| ch(app, c));
}

#[test]
fn the_main_menu_shows_the_logo_the_entries_and_the_seed() {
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
fn the_title_lantern_and_reflection_glow_only_with_animations_on() {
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
fn new_run_app() -> App {
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.mode, Mode::NewRun);
    app
}

#[test]
fn starting_a_run_uses_the_seed_in_the_field() {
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
fn starting_a_run_plays_the_bog_and_any_key_skips_it_without_acting() {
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
fn the_bog_is_skipped_when_animations_are_off() {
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
fn only_going_into_a_run_plays_the_bog() {
    let mut app = menu_app();
    app.set_anim_speed(AnimSpeed::Normal);
    render(&mut app);
    key(&mut app, KeyCode::Enter); // the new-run dialog: a wipe, not the bog
    render(&mut app);
    assert!(!app.anim.in_intro());
    assert!(app.anim.in_transition());
}

#[test]
fn r_picks_a_new_random_seed() {
    let mut app = new_run_app();
    ch(&mut app, 'r');
    assert_ne!(app.session.menu.seed, seed());
    let text = render(&mut app);
    assert!(text.contains(&app.session.menu.seed.to_string()), "{text}");
    key(&mut app, KeyCode::Enter); // Begin
    assert_eq!(app.session.run.seed, app.session.menu.seed);
}

#[test]
fn a_seed_can_be_typed_in() {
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
fn letters_that_are_menu_keys_can_be_typed_into_the_seed() {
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
fn seed_input_is_capped_and_a_bad_seed_is_refused() {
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
fn escape_abandons_a_seed_edit() {
    let mut app = new_run_app();
    ch(&mut app, 'e');
    type_text(&mut app, "abc");
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.menu.editing, None);
    assert_eq!(app.session.menu.seed, seed());
    assert!(!app.session.quit);
}

#[test]
fn the_seed_field_works_with_the_mouse() {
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
fn quitting_from_the_menu_needs_no_confirmation() {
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
fn the_menu_cursor_follows_the_mouse() {
    let mut app = menu_app();
    render(&mut app);
    let (x, y) = center_of(&app, Hit::Choice(2));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.cursor, 2);
}

#[test]
fn the_library_opens_from_the_menu_and_returns_to_it() {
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
fn the_library_has_cards_relics_and_enemies() {
    let mut app = menu_app();
    ch(&mut app, '3'); // third entry: Library
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '2');
    assert_eq!(app.session.library.tab, LibTab::Relics);
    let text = render(&mut app);
    for (i, r) in gloam_core::relic::RelicId::ALL.iter().enumerate() {
        app.session.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(r.name()), "{} missing\n{text}", r.name());
    }
    app.session.library.cursor = 0;
    assert!(
        text.contains("draw 2 extra cards"),
        "first relic's text\n{text}"
    );

    ch(&mut app, '3');
    assert_eq!(app.session.library.tab, LibTab::Enemies);
    for (i, k) in gloam_core::enemy::EnemyKind::ALL.iter().enumerate() {
        app.session.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(k.name()), "{} missing\n{text}", k.name());
    }
    app.session.library.cursor = 0;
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
fn every_card_can_be_reached_and_seen_in_the_library() {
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
        app.session.library.cursor,
        CardId::ALL.len() - 1,
        "stops at the last card"
    );
}

#[test]
fn the_card_grid_scrolls_by_rows() {
    let mut app = menu_app();
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    assert_eq!(app.session.library.scroll, 0);
    key(&mut app, KeyCode::Down); // row 1
    assert_eq!(
        (app.session.library.cursor, app.session.library.scroll),
        (5, 0)
    );
    key(&mut app, KeyCode::Down); // row 2: scrolls
    assert_eq!(
        (app.session.library.cursor, app.session.library.scroll),
        (10, 1)
    );
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::Up);
    assert_eq!(
        (app.session.library.cursor, app.session.library.scroll),
        (0, 0)
    );
    key(&mut app, KeyCode::End);
    let last = CardId::ALL.len() - 1;
    assert_eq!(app.session.library.cursor, last);
    assert_eq!(app.session.library.scroll, last / 5 - 1);
}

#[test]
fn the_library_works_with_the_mouse() {
    let mut app = menu_app();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(2));
    render(&mut app);
    click_hit(&mut app, Hit::LibTab(2));
    assert_eq!(app.session.library.tab, LibTab::Enemies);
    render(&mut app);
    click_hit(&mut app, Hit::LibItem(2));
    assert_eq!(app.session.library.cursor, 2);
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
fn tab_cycles_the_library_tabs() {
    let mut app = menu_app();
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    for want in &LibTab::ALL[1..] {
        key(&mut app, KeyCode::Tab);
        assert_eq!(app.session.library.tab, *want);
    }
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.session.library.tab, LibTab::Cards);
    key(&mut app, KeyCode::BackTab);
    assert_eq!(app.session.library.tab, *LibTab::ALL.last().unwrap());
}

#[test]
fn the_characters_tab_shows_each_character_whole() {
    use gloam_core::character::Character;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '5');
    assert_eq!(app.session.library.tab, LibTab::Characters);
    assert_eq!(app.library_len(), Character::ALL.len());
    for (i, who) in Character::ALL.into_iter().enumerate() {
        app.session.library.cursor = i;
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
fn enter_on_an_ancient_opens_their_whole_picture_and_a_key_closes_it() {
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
    assert!(app.lib_ui.art && app.session.library.tab == LibTab::Ancients);
    // Nor does the pointer: it keeps the choice it had.
    for kind in [
        MouseEventKind::Moved,
        MouseEventKind::Drag(MouseButton::Left),
        MouseEventKind::ScrollDown,
    ] {
        mouse(&mut app, kind, 40, 12);
    }
    assert!(app.lib_ui.art);
    assert_eq!(app.session.library.cursor, 1);
    key(&mut app, KeyCode::Esc);
    assert!(!app.lib_ui.art);
    assert_eq!(
        app.session.mode,
        Mode::Library,
        "Esc closed the picture, not the library"
    );
    assert_eq!(app.session.library.cursor, 1);
}

#[test]
fn the_ancients_picture_opens_from_its_button_and_from_a_second_click() {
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
    assert!(!app.lib_ui.art && app.session.library.cursor == 2);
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
fn pointing_at_a_row_of_a_long_list_does_not_scroll_it_under_the_pointer() {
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
    assert_eq!(app.session.library.cursor, top);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), x, y);
    assert_eq!(
        app.session.library.cursor, top,
        "the click picked the row it was on"
    );
}

#[test]
fn the_library_lists_the_ancients_with_what_they_offer() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '4');
    assert_eq!(app.session.library.tab, LibTab::Ancients);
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
        app.session.library.cursor = i;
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
fn a_max_hp_price_built_into_a_relic_reads_like_the_ancients_own() {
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
        app.session.library.cursor = who;
        let text = render(&mut app);
        assert!(text.contains(price), "{price}\n{text}");
        assert!(!text.contains(gone), "said twice: {gone}\n{text}");
    }
}

/// The color of the first cell where `needle` starts on the screen.
fn color_of(buf: &Buffer, needle: &str) -> Option<ratatui::style::Color> {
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
fn the_price_of_a_relic_is_red_in_the_library() {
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
        app.session.library.cursor = app.library_relics().iter().position(|r| *r == id).unwrap();
        let buf = render_buf(&mut app);
        assert_eq!(color_of(&buf, price), Some(theme::BAD), "{id:?}");
        let c = color_of(&buf, good).unwrap_or_else(|| panic!("{id:?}: {good}"));
        assert_ne!(c, theme::BAD, "{id:?}");
    }
}

#[test]
fn library_relics_show_their_icon_and_no_shop_price() {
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
fn the_quit_dialog_can_leave_the_run_saved_for_the_menu() {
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
fn the_dialog_menu_button_works_with_the_mouse() {
    let mut app = App::new(seed());
    ch(&mut app, 'q');
    render(&mut app);
    click_hit(&mut app, Hit::ConfirmMenu);
    assert_eq!(app.session.mode, Mode::Menu);
    assert!(!app.session.quit && !app.confirm_quit);
}

#[test]
fn game_over_leads_back_to_the_menu() {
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
fn random_input_on_the_menu_and_library_never_panics() {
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

// ---- upgrades and card tooltips -------------------------------------------

/// A run standing at a rest site.
fn at_a_rest_site() -> App {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.room = Some(gloam_core::run::Room::Rest);
    assert_eq!(app.session.screen(), Screen::Rest);
    app
}

#[test]
fn rest_sites_offer_an_upgrade() {
    let mut app = at_a_rest_site();
    let text = render(&mut app);
    for want in ["Rest", "Upgrade a card", "Leave"] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    let titles: Vec<String> = app
        .session
        .entries()
        .into_iter()
        .map(|e| e.full_title(&gloam_tui::icons::entry_icon))
        .collect();
    assert_eq!(
        titles,
        vec!["\u{f004} Rest", "\u{f062} Upgrade a card", "Leave"]
    );
}

#[test]
fn upgrading_a_card_at_a_rest_site() {
    let mut app = at_a_rest_site();
    let hp = app.session.run.hp;
    app.session.run.hp = hp - 10;
    ch(&mut app, '2'); // Upgrade a card
    key(&mut app, KeyCode::Enter);
    let text = render(&mut app);
    assert!(text.contains("Upgrade which card?"), "{text}");
    // The deck is shown as cards.
    assert!(text.contains("╭ Cut ") && text.contains("Deal 6"), "{text}");
    // Picking one shows it beside what it becomes, and nothing happens yet.
    key(&mut app, KeyCode::Enter);
    assert!(app.session.run.deck.iter().all(|c| !c.upgraded));
    let text = render(&mut app);
    assert!(text.contains("Deal 6") && text.contains("Deal 8"), "{text}");
    assert!(
        text.contains("Upgrade ") && text.contains("Back (Esc)"),
        "{text}"
    );
    assert!(text.contains("╭ Cut+ ") && text.contains("▶"), "{text}");
    // Enter again upgrades it.
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.run.deck.iter().filter(|c| c.upgraded).count(),
        1
    );
    assert!(app.session.run.deck[0].upgraded);
    assert_eq!(
        app.session.run.hp,
        hp - 10,
        "upgrading is instead of resting"
    );
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn you_rest_by_the_fire_in_your_resting_pose() {
    use gloam_tui::art::Pose;
    let mut app = at_a_rest_site();
    let screen = render(&mut app);
    let frame = gloam_tui::art::frame(app.session.run.character, Pose::Resting);
    let row = frame
        .art
        .iter()
        .find(|r| r.contains('─') && !r.contains('╭'))
        .map(|r| r.trim())
        .expect("the resting pose has its eyes shut");
    assert!(screen.contains(row), "no {row:?} on the screen:\n{screen}");
    // The standing pose is not there.
    let standing = gloam_tui::art::character(app.session.run.character)[4].trim();
    assert!(!screen.contains(standing), "{standing:?}");
}

#[test]
fn upgrade_picker_can_be_backed_out_of() {
    let mut app = at_a_rest_site();
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Rest);
    assert!(app.session.run.deck.iter().all(|c| !c.upgraded));
}

#[test]
fn upgraded_cards_are_greyed_out_in_the_upgrade_picker() {
    let mut app = at_a_rest_site();
    app.session.run.deck[0].upgraded = true;
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter);
    let entries = app.session.entries();
    assert!(!entries[0].enabled && entries[0].title.contains("Cut+"));
    assert!(entries[0].detail.contains("Already upgraded"));
    assert!(entries[1].enabled);
    // Choosing the disabled one does nothing.
    app.session.run.hp -= 1;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Rest);
    assert!(app.session.notice.is_some());
}

#[test]
fn the_selected_hand_card_gets_a_tooltip_after_a_pause() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Sting]);
    ch(&mut app, '1');
    let text = render(&mut app);
    assert!(!text.contains("25% less attack damage"), "not yet\n{text}");
    app.tick(500);
    assert!(!render(&mut app).contains("25% less attack damage"));
    app.tick(200);
    let text = render(&mut app);
    assert!(text.contains("25% less attack damage"), "Weak\n{text}");
    assert!(
        text.contains("Upgrade:") && text.contains("Apply 2 Weak"),
        "{text}"
    );
}

/// Where the card explanation starts: the (column, row) of its "Upgrade:" line.
fn tip_corner(text: &str) -> (usize, usize) {
    text.lines()
        .enumerate()
        .find_map(|(y, l)| l.find("Upgrade:").map(|b| (l[..b].chars().count(), y)))
        .expect("an explanation on screen")
}

#[test]
fn the_hand_card_explanation_is_beside_the_lifted_card() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting; 10]);
    app.session.combat.as_mut().unwrap().select(4);
    ch(&mut app, '5');
    render(&mut app);
    let card = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(4))
        .unwrap()
        .rect;
    app.tick(1000);
    let text = render(&mut app);
    let (x, y) = tip_corner(&text);
    let (x, y) = (x as u16, y as u16);
    assert!(
        x >= card.right() || x + 8 <= card.x,
        "beside, not over: {card:?} at {x}"
    );
    assert!(
        y >= card.y.saturating_sub(1),
        "not above the card: {card:?} at {y}"
    );
}

#[test]
fn a_shop_card_explanation_is_beside_it() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::BuyCard(1));
    look_at(&mut app, at);
    let text = render(&mut app);
    let (x, y) = tip_corner(&text);
    let (x, y) = (x as u16, y as u16);
    let card = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Choice(at))
        .unwrap()
        .rect;
    assert!(
        x >= card.right() || x + 8 <= card.x,
        "beside: {card:?} at {x}"
    );
    assert!(y < card.bottom(), "not below the card: {card:?} at {y}");
}

fn hover_card(app: &mut App, i: usize) {
    render(app);
    let (x, y) = center_of(app, Hit::Card(i));
    mouse(app, MouseEventKind::Moved, x, y);
}

#[test]
fn the_tooltip_follows_keys_and_mouse_each_after_its_own_pause() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting, CardId::Slink, CardId::Miasma]);
    ch(&mut app, '1');
    app.tick(700);
    let text = render(&mut app);
    assert!(
        text.contains("25% less attack damage") && !text.contains("Stays in your hand"),
        "{text}"
    );
    key(&mut app, KeyCode::Right);
    let text = render(&mut app);
    assert!(
        !text.contains("Stays in your hand") && !text.contains("25% less attack damage"),
        "moving starts the wait again\n{text}"
    );
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Stays in your hand"), "{text}");
    assert!(!text.contains("25% less attack damage"), "{text}");
    hover_card(&mut app, 2);
    assert!(!render(&mut app).contains("rest of the fight"), "not yet");
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("rest of the fight"), "Power\n{text}");
    assert!(!text.contains("Stays in your hand"), "{text}");
}

#[test]
fn moving_the_mouse_off_the_cards_dismisses_the_tooltip() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting, CardId::Slink]);
    hover_card(&mut app, 0);
    app.tick(700);
    assert!(render(&mut app).contains("25% less attack damage"));
    mouse(&mut app, MouseEventKind::Moved, 3, 3);
    let text = render(&mut app);
    assert!(!text.contains("25% less attack damage"), "{text}");
    app.tick(5000);
    assert!(!render(&mut app).contains("25% less attack damage"));
    hover_card(&mut app, 0);
    assert!(!render(&mut app).contains("25% less attack damage"));
    app.tick(700);
    assert!(render(&mut app).contains("25% less attack damage"));
}

#[test]
fn resting_on_one_card_counts_even_if_the_mouse_jiggles() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting, CardId::Slink]);
    hover_card(&mut app, 0);
    app.tick(400);
    let (x, y) = center_of(&app, Hit::Card(0));
    mouse(&mut app, MouseEventKind::Moved, x + 1, y);
    app.tick(250);
    assert!(render(&mut app).contains("25% less attack damage"));
}

#[test]
fn going_from_one_card_to_another_restarts_the_wait() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Sting, CardId::Slink]);
    hover_card(&mut app, 0);
    app.tick(500);
    hover_card(&mut app, 1);
    app.tick(500);
    let text = render(&mut app);
    assert!(!text.contains("Stays in your hand"), "{text}");
    app.tick(200);
    assert!(render(&mut app).contains("Stays in your hand"));
}

#[test]
fn no_tooltip_while_aiming_so_the_enemies_stay_visible() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Sting]);
    ch(&mut app, '1');
    app.tick(700);
    assert!(render(&mut app).contains("25% less attack damage"));
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    app.tick(700);
    let text = render(&mut app);
    assert!(!text.contains("25% less attack damage"), "{text}");
}

#[test]
fn upgraded_cards_in_hand_show_their_upgrade() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    app.session.combat.as_mut().unwrap().combat.hand[0].upgraded = true;
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 40;
    let text = render(&mut app);
    assert!(text.contains("Cut+") && text.contains("Deal 8"), "{text}");
    ch(&mut app, '1');
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Upgraded"), "the tooltip says so\n{text}");
    let enemy_hp = app.session.combat.as_ref().unwrap().combat.enemies[0].hp;
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.enemies[0].hp,
        enemy_hp - 8
    );
}

#[test]
fn the_card_rewards_explain_the_card_you_look_at_after_a_pause() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    win_the_fight(&mut app);
    assert_eq!(app.session.screen(), Screen::Rewards);
    app.tick(2000);
    let text = render(&mut app);
    assert!(!text.contains("Upgrade"), "{text}");
    key(&mut app, KeyCode::Down); // the way to the cards
    key(&mut app, KeyCode::Enter);
    assert!(!render(&mut app).contains("Upgrade"), "not yet");
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Upgrade"), "{text}");
}

#[test]
fn u_shows_the_deck_upgraded_and_back() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'd');
    let text = render(&mut app);
    assert!(!text.contains("Cut+") && text.contains("Deal 6"), "{text}");
    ch(&mut app, 'u');
    assert!(app.session.viewer.upgrades);
    assert_eq!(
        app.session.viewer.open,
        Some(Overlay::Deck),
        "u does not close it"
    );
    let text = render(&mut app);
    assert!(text.contains("Cut+") && text.contains("Deal 8"), "{text}");
    assert!(text.contains("showing every card upgraded"), "{text}");
    ch(&mut app, 'u');
    let text = render(&mut app);
    assert!(!text.contains("Cut+"), "{text}");
}

#[test]
fn the_deck_lists_real_upgrades_separately() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.deck[0].upgraded = true; // one of the five Cuts
    ch(&mut app, 'd');
    let text = render(&mut app);
    assert!(text.contains("Cut+"), "{text}");
    assert!(!text.contains('×'), "{text}");
}

#[test]
fn the_upgrade_preview_resets_when_the_viewer_reopens() {
    let mut app = App::new(seed());
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'd');
    ch(&mut app, 'u');
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'd');
    assert!(!app.session.viewer.upgrades);
}

#[test]
fn u_shows_the_library_upgraded() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    let text = render(&mut app);
    assert!(text.contains("Deal 6") && !text.contains("Cut+"), "{text}");
    assert!(text.contains("u: show upgraded cards"), "{text}");
    ch(&mut app, 'u');
    assert!(app.session.library.upgraded);
    let text = render(&mut app);
    assert!(text.contains("Cut+") && text.contains("Deal 8"), "{text}");
    assert!(text.contains("u: showing upgraded cards"), "{text}");
    // The panel for the selected card explains keywords.
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Right); // Sting
    let text = render(&mut app);
    assert!(text.contains("25% less attack damage"), "{text}");
    assert!(text.contains("Upgraded"), "{text}");
    // It survives changing tabs and back.
    ch(&mut app, '2');
    ch(&mut app, '1');
    assert!(app.session.library.upgraded);
}

#[test]
fn the_library_panel_follows_the_selected_card() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    let text = render(&mut app);
    assert!(
        text.contains("Upgrade:") && text.contains("Deal 8 damage."),
        "{text}"
    );
    for _ in 0..3 {
        key(&mut app, KeyCode::Right);
    }
    let text = render(&mut app);
    assert!(text.contains("Apply 2 Weak"), "Sting's upgrade\n{text}");
}

// ---- relics ---------------------------------------------------------------

#[test]
fn the_library_lists_every_relic_including_ancient_relics() {
    use gloam_core::relic::RelicId;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '2');
    let text = render(&mut app);
    assert!(
        text.contains(&format!("Relics ({})", RelicId::ALL.len())),
        "{text}"
    );
    for (i, r) in RelicId::ALL.iter().enumerate() {
        app.session.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(r.name()), "{} missing\n{text}", r.name());
    }
    assert!(text.contains("Ancient"), "{text}");
    // The last one is far down the list and still on screen when it is picked.
    app.session.library.cursor = RelicId::ALL.len() - 1;
    let text = render(&mut app);
    assert!(text.contains("> "), "{text}");
}

#[test]
fn the_chalice_disables_resting_at_a_rest_site() {
    let mut app = at_a_rest_site();
    app.session
        .run
        .gain_relic(gloam_core::relic::RelicId::ChaliceOfRot);
    let entries = app.session.entries();
    assert!(!entries[0].enabled, "Rest is off");
    assert!(entries[0].detail.contains("Chalice"));
    assert!(entries[1].enabled, "upgrading is still fine");
    let text = render(&mut app);
    assert!(text.contains("forbids healing"), "{text}");
}

#[test]
fn relic_effects_show_up_in_the_combat_log() {
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.gain_relic(RelicId::BloodiedBanner);
    let first = app.session.run.available_nodes()[0];
    app.session.run.enter_node(first).unwrap();
    // The first fight starts with the Banner's Strength.
    key(&mut app, KeyCode::Char('x')); // let the app sync
    let ui = app.session.combat.as_ref().expect("in a fight");
    assert_eq!(
        ui.combat
            .player
            .statuses
            .get(gloam_core::status::Status::Strength),
        3
    );
}

// ---- new enemies ---------------------------------------------------------

/// A fight against exactly these enemies.
fn fight_against(enemies: &[gloam_core::enemy::EnemyKind]) -> App {
    use gloam_core::card::haunter_starter_deck;
    use gloam_core::combat::Combat;
    use gloam_core::encounter::EncounterId;
    use gloam_core::rewards::RoomKind;
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    let combat = Combat::new(seed(), 0, &haunter_starter_deck(), 70, 70, enemies);
    app.session.combat = Some(gloam_middle::combat_session::CombatSession::new(
        combat,
        RoomKind::Normal,
        EncounterId::LeechPair,
    ));
    app
}

#[test]
fn burn_shows_as_an_unplayable_status_card_and_refuses_to_play() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::CinderMoth]);
    set_hand(&mut app, &[CardId::Burn]);
    let text = render(&mut app);
    assert!(
        text.contains("Burn") && text.contains("Unplayable"),
        "{text}"
    );
    assert!(text.contains("Status"), "{text}");
    // The text wraps at 12 columns, so "Take 2" and "damage." are on separate lines.
    assert!(
        text.contains("Take 2") && text.contains("damage."),
        "{text}"
    );
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.hand.len(), 1, "it stays in hand");
    assert!(ui.targeting.is_none());
}

#[test]
fn new_intents_have_labels() {
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[
        EnemyKind::GutterRat,
        EnemyKind::MotherMire,
        EnemyKind::LanternToad,
    ]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].intent = gloam_core::enemy::gutter_rat::STEAL_MOVE;
        c.enemies[1].intent = gloam_core::enemy::mother_mire::SUMMON;
        c.enemies[2].intent = gloam_core::enemy::lantern_toad::CROAK;
    }
    let text = render(&mut app);
    use gloam_tui::icons::{INTENT_ATTACK, INTENT_BLOCK, INTENT_BUFF, INTENT_DEBUFF};
    // The intents are icons only: no move names, no words.
    for icon in [INTENT_ATTACK, INTENT_BLOCK, INTENT_BUFF, INTENT_DEBUFF] {
        assert!(text.contains(icon), "{icon} missing\n{text}");
    }
    for word in ["Steal", "Summon", "Buff", "Croak", "Debuff"] {
        assert!(!text.contains(word), "{word} should not be shown\n{text}");
    }
}

#[test]
fn a_dying_cluster_is_replaced_on_screen_and_logged() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::SporeCluster, EnemyKind::MireLeech]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 1;
    set_hand(&mut app, &[CardId::Cut]);
    key(&mut app, KeyCode::Enter); // aim
    key(&mut app, KeyCode::Enter); // at the first enemy
    let text = render(&mut app);
    assert!(!text.contains("Spore Cluster"), "{text}");
    ch(&mut app, 'c');
    let text = render(&mut app);
    assert!(text.contains("A Sporeling appears"), "{text}");
}

#[test]
fn stealing_is_logged_and_the_card_comes_back() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::GutterRat]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].hp = 40;
        c.enemies[0].intent = gloam_core::enemy::gutter_rat::STEAL_MOVE;
    }
    ch(&mut app, 'e');
    ch(&mut app, 'c');
    let text = render(&mut app);
    assert!(text.contains("steals"), "{text}");
    ch(&mut app, 'c');
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].hp = 1;
    }
    set_hand(&mut app, &[CardId::Cut]);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'c');
    let text = render(&mut app);
    assert!(text.contains("returned to your discard pile"), "{text}");
}

#[test]
fn the_library_describes_every_enemy_and_its_moves() {
    use gloam_core::enemy::EnemyKind;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '3');
    for (i, k) in EnemyKind::ALL.iter().enumerate() {
        app.session.library.cursor = i;
        let text = render(&mut app);
        assert!(text.contains(k.name()), "{} missing\n{text}", k.name());
    }
    app.session.library.cursor = 0;
    // Look at the rat.
    let rat = EnemyKind::ALL
        .iter()
        .position(|k| *k == EnemyKind::GutterRat)
        .unwrap();
    for _ in 0..rat {
        key(&mut app, KeyCode::Down);
    }
    let text = render(&mut app);
    assert!(text.contains("Steal a card from"), "{text}");
    assert!(text.contains("get the card back"), "{text}");
    // And the boss.
    let boss = EnemyKind::ALL
        .iter()
        .position(|k| *k == EnemyKind::MotherMire)
        .unwrap();
    key(&mut app, KeyCode::Home);
    for _ in 0..boss {
        key(&mut app, KeyCode::Down);
    }
    let text = render(&mut app);
    assert!(text.contains("Summon a Mire Leech"), "{text}");
    assert!(text.contains("Mother Mire (boss)"), "{text}");
}

#[test]
fn every_group_renders_without_overflowing_the_stage() {
    use gloam_core::encounter::EncounterId;
    for enc in EncounterId::ALL {
        let mut app = fight_against(enc.enemies());
        let text = render(&mut app);
        for e in app.session.combat.as_ref().unwrap().combat.enemies.iter() {
            let hp = format!("HP {}/{}", e.hp, e.max_hp);
            assert!(text.contains(&hp), "{enc:?}: {hp} missing\n{text}");
        }
        // One click region per enemy.
        let regions = app
            .hits
            .iter()
            .filter(|h| matches!(h.hit, Hit::Enemy(_)))
            .count();
        assert_eq!(regions, enc.enemies().len(), "{enc:?}");
    }
}

// ---- animation ------------------------------------------------------------

use gloam_tui::anim::{Anchor, AnimSpeed};

/// A fight with animations on. Everything has been drawn once and the
/// opening cards are still in the air.
fn animated_fight(enemies: &[gloam_core::enemy::EnemyKind]) -> App {
    let mut app = fight_against(enemies);
    app.set_anim_speed(AnimSpeed::Normal);
    mouse(&mut app, MouseEventKind::Moved, 0, 0); // flushes the opening events
    render(&mut app); // records where everything is
    app
}

/// Let everything finish.
fn settle(app: &mut App) {
    for _ in 0..200 {
        app.tick(50);
        render(app);
        if !app.animating() {
            return;
        }
    }
    panic!("never settled");
}

/// Some intent icon is on screen.
fn shows_intent(text: &str) -> bool {
    use gloam_tui::icons::{INTENT_ATTACK, INTENT_BLOCK, INTENT_BUFF, INTENT_DEBUFF};
    [INTENT_ATTACK, INTENT_BLOCK, INTENT_BUFF, INTENT_DEBUFF]
        .iter()
        .any(|&i| text.contains(i))
}

#[test]
fn an_enemys_intent_is_hidden_once_it_has_acted_and_back_when_your_turn_begins() {
    use gloam_core::combat::Phase;
    use gloam_core::enemy::EnemyKind;
    let mut app = animated_fight(&[EnemyKind::MireLeech]);
    settle(&mut app);
    assert!(shows_intent(&render(&mut app)), "shown on your own turn");
    ch(&mut app, 'e');
    // Until it acts the intent is still there.
    app.tick(10);
    assert!(app.animating() && !app.anim.intent_hidden(0));
    assert!(
        shows_intent(&render(&mut app)),
        "still there before it acts"
    );
    let mut waited = 0;
    while !app.anim.intent_hidden(0) && waited < 40 {
        app.tick(25);
        waited += 1;
    }
    assert!(app.animating() && app.anim.intent_hidden(0));
    assert!(!shows_intent(&render(&mut app)), "gone once it has acted");
    // Still gone while the enemy is mid-attack.
    app.tick(300);
    assert!(app.animating());
    assert!(!shows_intent(&render(&mut app)), "gone while it acts");
    settle(&mut app);
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert!(c.phase == Phase::PlayerTurn && c.enemies[0].is_alive());
    assert!(!app.anim.intent_hidden(0));
    assert!(shows_intent(&render(&mut app)), "back for your next turn");
}

#[test]
fn a_pilot_enemy_shows_the_frame_of_its_move_while_it_acts() {
    use gloam_core::enemy::{EnemyKind, rot_hound};
    let mut app = animated_fight(&[EnemyKind::RotHound]);
    settle(&mut app);
    let idle = render(&mut app);
    // A row only the `lunge` (or the `howl`) frame has, for the move it is going to make.
    let mv = app.session.combat.as_ref().unwrap().combat.enemies[0].intent;
    let row = if mv == rot_hound::LUNGE {
        "╱ ╱          ╲ ╲"
    } else {
        "│▼ ▲ ▼ ▼▒"
    };
    assert!(!idle.contains(row), "not before it acts");
    ch(&mut app, 'e');
    let mut seen = false;
    for _ in 0..80 {
        app.tick(15);
        seen |= render(&mut app).contains(row);
    }
    assert!(seen, "{mv:?}: its frame was on screen while it acted");
    settle(&mut app);
    assert!(!render(&mut app).contains(row), "and is gone afterwards");
}

#[test]
fn with_animations_off_a_pilot_enemy_never_leaves_its_idle_frame() {
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    assert!(!app.anim.enabled());
    ch(&mut app, 'e');
    for _ in 0..20 {
        app.tick(50);
        let text = render(&mut app);
        assert!(!text.contains("╱ ╱          ╲ ╲") && !text.contains("│▼ ▲ ▼ ▼▒"));
    }
}

#[test]
fn with_animations_off_the_intent_is_there_at_once_on_the_new_turn() {
    use gloam_core::combat::Phase;
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::MireLeech]);
    assert!(!app.anim.enabled());
    ch(&mut app, 'e');
    assert!(!app.anim.intent_hidden(0));
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert!(c.phase == Phase::PlayerTurn);
    assert!(shows_intent(&render(&mut app)));
}

#[test]
fn animations_are_off_unless_asked_for() {
    assert_eq!(App::new(seed()).anim.speed(), AnimSpeed::Off);
    assert_eq!(App::main_menu(seed()).anim.speed(), AnimSpeed::Off);
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
    set_hand(&mut app, &[gloam_core::card::CardId::Cut]);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(!app.animating(), "nothing is scheduled");
    assert_eq!(app.anim.flights().count(), 0);
}

#[test]
fn the_menu_steps_through_animation_speeds() {
    let mut app = App::main_menu(seed());
    let text = render(&mut app);
    assert!(text.contains("Settings"), "{text}");
    ch(&mut app, '5'); // Settings
    key(&mut app, KeyCode::Enter);
    assert!(app.options.is_some());
    let text = render(&mut app);
    assert!(
        text.contains("Settings") && text.contains("Tooltip delay"),
        "{text}"
    );
    assert!(
        !text.contains("Abandon") && !text.contains("Quit game"),
        "{text}"
    );
    for want in [AnimSpeed::Fast, AnimSpeed::Normal, AnimSpeed::Off] {
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.anim.speed(), want);
        let text = render(&mut app);
        assert!(text.contains(&format!("◂ {} ▸", want.name())), "{text}");
    }
    // Down stops at the last setting; q does not quit from here.
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    ch(&mut app, 'q');
    assert!(!app.session.quit && !app.confirm_quit);
    key(&mut app, KeyCode::Esc);
    assert!(app.options.is_none());
    assert_eq!(app.session.screen(), Screen::Title);
}

#[test]
fn the_opening_hand_is_dealt_card_by_card() {
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    let hand = &app.session.combat.as_ref().unwrap().combat.hand;
    assert!(hand.len() >= 5);
    assert!(
        hand.iter().all(|c| app.anim.hidden(c.uid)),
        "none has arrived yet"
    );
    assert!(app.animating());
    app.tick(150);
    assert!(app.anim.flights().count() >= 1);
}

/// A card's cost block is on the screen.
fn has_card_cost(text: &str) -> bool {
    (0..=3).any(|n| text.contains(&format!("▐ {n} ▌")))
}

#[test]
fn drawn_cards_arrive_and_become_visible() {
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    let before = render(&mut app);
    assert!(
        !has_card_cost(&before),
        "no card is on screen yet\n{before}"
    );
    settle(&mut app);
    let after = render(&mut app);
    assert!(has_card_cost(&after), "{after}");
    let hand = &app.session.combat.as_ref().unwrap().combat.hand;
    assert!(hand.iter().all(|c| !app.anim.hidden(c.uid)));
}

#[test]
fn playing_a_card_sends_it_to_its_target_and_shows_the_hit_landing() {
    use gloam_core::card::CardId;
    use gloam_core::event::Combatant;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 90;
    app.session.combat.as_mut().unwrap().combat.enemies[0].max_hp = 90;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter); // aim
    key(&mut app, KeyCode::Enter); // play on the first enemy
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.enemies[0].hp,
        84
    );
    assert!(app.animating());

    // The card is in the air toward the enemy.
    let to: Vec<Anchor> = app.anim.flights().map(|f| f.to).collect();
    assert!(to.contains(&Anchor::Enemy(0)), "{to:?}");
    // The bar hasn't drained yet and the number hasn't appeared.
    assert_eq!(app.anim.hp(Combatant::Enemy(0), 84), 90);
    // Part-way through, the number is floating and the bar is draining.
    app.tick(330);
    let text = render(&mut app);
    assert!(text.contains("-6"), "{text}");
    app.tick(100);
    let mid = app.anim.hp(Combatant::Enemy(0), 84);
    assert!((84..=90).contains(&mid), "{mid}");
    settle(&mut app);
    assert_eq!(app.anim.hp(Combatant::Enemy(0), 84), 84);
}

#[test]
fn the_played_card_ends_up_in_the_discard_pile() {
    use gloam_core::card::CardId;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 90;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    app.tick(400);
    let last: Vec<Anchor> = app.anim.flights().map(|f| f.to).collect();
    assert!(last.contains(&Anchor::DiscardPile), "{last:?}");
}

#[test]
fn any_key_skips_the_animation_but_the_mouse_moving_does_not() {
    use gloam_core::card::CardId;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 90;
    set_hand(&mut app, &[CardId::Cut, CardId::Shroud]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(app.animating());
    mouse(&mut app, MouseEventKind::Moved, 3, 3);
    assert!(app.animating(), "hovering leaves it playing");
    ch(&mut app, 'x'); // any key
    assert!(!app.animating());
    assert_eq!(app.anim.flights().count(), 0);
}

#[test]
fn a_click_also_skips() {
    use gloam_core::card::CardId;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 90;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(app.animating());
    click(&mut app, 140, 2);
    assert!(!app.animating());
}

#[test]
fn skipping_never_changes_the_outcome() {
    use gloam_core::card::CardId;
    // The same plays with and without animation leave the same state.
    let play = |speed| {
        let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
        app.set_anim_speed(speed);
        mouse(&mut app, MouseEventKind::Moved, 0, 0);
        render(&mut app);
        app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 90;
        set_hand(&mut app, &[CardId::Cut, CardId::Cut, CardId::Shroud]);
        for _ in 0..2 {
            key(&mut app, KeyCode::Enter);
            key(&mut app, KeyCode::Enter);
        }
        ch(&mut app, 'e');
        let ui = app.session.combat.as_ref().unwrap();
        (
            ui.combat.enemies[0].hp,
            ui.combat.player.hp,
            ui.combat.hand.len(),
            ui.combat.turn,
        )
    };
    assert_eq!(play(AnimSpeed::Off), play(AnimSpeed::Normal));
    assert_eq!(play(AnimSpeed::Off), play(AnimSpeed::Fast));
}

#[test]
fn the_end_turn_plays_the_enemy_moves_one_after_another() {
    use gloam_core::enemy::EnemyKind;
    let mut app = animated_fight(&[EnemyKind::MireLeech, EnemyKind::MireLeech]);
    settle(&mut app);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].intent = gloam_core::enemy::mire_leech::BITE;
        c.enemies[1].intent = gloam_core::enemy::mire_leech::BITE;
    }
    render(&mut app);
    ch(&mut app, 'e');
    assert!(app.animating());
    // The player's HP bar hasn't dropped at the start...
    let real = app.session.combat.as_ref().unwrap().combat.player.hp;
    assert!(real <= 80 - 10 || real < 80);
    let shown_first = app.anim.hp(gloam_core::event::Combatant::Player, real);
    assert!(shown_first > real, "{shown_first} vs {real}");
    // ... and the hand is empty until the new cards are dealt.
    let hand = app.session.combat.as_ref().unwrap().combat.hand.clone();
    assert!(hand.iter().all(|c| app.anim.hidden(c.uid)), "not dealt yet");
    settle(&mut app);
    let text = render(&mut app);
    assert!(has_card_cost(&text), "the new hand has arrived\n{text}");
    assert!(hand.iter().all(|c| !app.anim.hidden(c.uid)));
    assert_eq!(
        app.anim.hp(gloam_core::event::Combatant::Player, real),
        real
    );
}

#[test]
fn the_victory_banner_waits_for_the_fight_to_finish_playing() {
    use gloam_core::card::CardId;
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 1;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().is_over());
    let text = render(&mut app);
    assert!(!text.contains("VICTORY"), "not yet\n{text}");
    settle(&mut app);
    let text = render(&mut app);
    assert!(text.contains("VICTORY"), "{text}");
}

#[test]
fn a_dying_enemy_crumbles_before_it_is_gone() {
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    let mut app = animated_fight(&[EnemyKind::SporeCluster, EnemyKind::MireLeech]);
    settle(&mut app);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 1;
    set_hand(&mut app, &[CardId::Cut]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    // The logic already says Sporeling; the screen still shows the cluster.
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.enemies[0].kind,
        EnemyKind::Sporeling
    );
    app.tick(120);
    render(&mut app);
    assert!(app.animating(), "still crumbling");
    settle(&mut app);
    let text = render(&mut app);
    // The cluster's art has a rim the Sporeling's doesn't.
    assert!(
        text.contains("│◉◉▒▒│") && !text.contains("╭─┴───┴──╮"),
        "{text}"
    );
}

#[test]
fn an_enemy_that_will_die_to_thorns_keeps_its_bar_until_it_does() {
    use gloam_core::enemy::EnemyKind;
    use gloam_core::status::Status;
    let mut app = animated_fight(&[EnemyKind::MireLeech, EnemyKind::MireLeech]);
    settle(&mut app);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].hp = 1;
        c.enemies[0].max_hp = 41;
        c.enemies[0].intent = gloam_core::enemy::mire_leech::BITE;
        c.enemies[1].intent = gloam_core::enemy::mire_leech::BITE;
        c.player.statuses.add(Status::Thorns, 5);
    }
    render(&mut app);
    ch(&mut app, 'e');
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert!(!c.enemies[0].is_alive(), "the thorns already killed it");
    let text = render(&mut app);
    assert!(text.contains("1/41"), "its bar is still there\n{text}");
    settle(&mut app);
    let text = render(&mut app);
    assert!(!text.contains("1/41"), "and gone once it has died\n{text}");
}

#[test]
fn changing_screens_wipes_from_the_old_picture() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    let before = render(&mut app); // the ancient
    assert!(before.contains(app.session.run.ancient.name()));
    app.session.run.offers.clear();
    mouse(&mut app, MouseEventKind::Moved, 0, 0);
    let wiping = render(&mut app); // now the map
    assert!(app.anim.in_transition());
    assert!(
        wiping.contains(app.session.run.ancient.name()) || wiping.contains("Act 1"),
        "still partly the old screen"
    );
    settle(&mut app);
    let after = render(&mut app);
    assert!(!app.anim.in_transition());
    assert!(
        !after.contains(app.session.run.ancient.greeting(app.session.run.character)),
        "{after}"
    );
}

#[test]
fn no_wipe_when_animations_are_off() {
    let mut app = App::new(seed());
    render(&mut app);
    app.session.run.offers.clear();
    render(&mut app);
    assert!(!app.anim.in_transition());
    assert!(!app.animating());
}

#[test]
fn claiming_a_reward_card_flies_it_to_the_deck() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    into_fight(&mut app);
    win_the_fight(&mut app);
    assert_eq!(app.session.screen(), Screen::Rewards);
    settle(&mut app);
    key(&mut app, KeyCode::Down); // the way to the cards
    key(&mut app, KeyCode::Enter); // the picker; its first card is picked out
    render(&mut app);
    let deck = app.session.run.deck.len();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.deck.len(), deck + 1);
    let to: Vec<Anchor> = app.anim.flights().map(|f| f.to).collect();
    assert!(to.contains(&Anchor::Deck), "{to:?}");
    // The top bar shows the deck count it is flying to.
    let text = render(&mut app);
    assert!(
        text.contains(&format!("Deck {}", app.session.run.deck.len())),
        "{text}"
    );
}

#[test]
fn gold_and_relic_claims_float_a_label() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    into_fight(&mut app);
    win_the_fight(&mut app);
    settle(&mut app);
    render(&mut app);
    key(&mut app, KeyCode::Enter); // the gold is first
    let labels: Vec<String> = app.anim.floaters().map(|(f, _)| f.text.clone()).collect();
    assert!(labels.iter().any(|l| l.contains("gold")), "{labels:?}");
}

#[test]
fn the_menu_highlight_pulses_when_it_moves() {
    let mut app = App::main_menu(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    render(&mut app);
    key(&mut app, KeyCode::Down);
    render(&mut app);
    assert!(app.anim.pulse(1) > 0.5);
    assert_eq!(app.anim.pulse(0), 0.0);
    settle(&mut app);
    assert_eq!(app.anim.pulse(1), 0.0);
}

#[test]
fn the_pile_counters_are_where_cards_fly_to() {
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    let a = &app.anchors;
    for (name, r) in [
        ("draw", a.draw_pile),
        ("discard", a.discard_pile),
        ("exhaust", a.exhaust_pile),
    ] {
        assert!(r.width > 0 && r.y > 20, "{name}: {r:?}");
    }
    assert!(a.draw_pile.x < a.exhaust_pile.x && a.exhaust_pile.x < a.discard_pile.x);
    assert_eq!(a.enemies.len(), 1);
    assert!(a.hand.len() >= 5);
    assert!(a.deck.width > 0 && a.gold.width > 0 && a.relics.width > 0);
    let _ = &mut app;
}

#[test]
fn random_play_with_animations_and_time_never_panics() {
    use gloam_core::encounter::EncounterId;
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = move |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % n
    };
    for enc in EncounterId::ALL {
        for speed in [AnimSpeed::Fast, AnimSpeed::Normal] {
            let mut app = fight_against(enc.enemies());
            app.set_anim_speed(speed);
            app.session.combat.as_mut().unwrap().combat.player.hp = 500;
            for _ in 0..250 {
                if app.session.screen() != Screen::Combat {
                    break;
                }
                match next(6) {
                    0 => key(&mut app, KeyCode::Enter),
                    1 => key(&mut app, KeyCode::Right),
                    2 => ch(&mut app, 'e'),
                    3 => mouse(
                        &mut app,
                        MouseEventKind::Moved,
                        next(150) as u16,
                        next(40) as u16,
                    ),
                    4 => click(&mut app, next(150) as u16, next(40) as u16),
                    _ => {}
                }
                app.tick(next(120));
                render(&mut app);
            }
        }
    }
}

// ---- piles, deck, hovers and the options menu --------------------------------

#[test]
fn the_piles_are_spread_out_and_the_deck_is_top_right() {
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

fn hover(app: &mut App, hit: Hit) {
    render(app);
    let (x, y) = center_of(app, hit);
    mouse(app, MouseEventKind::Moved, x, y);
}

#[test]
fn resting_the_mouse_on_energy_the_piles_and_end_turn_explains_them() {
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
fn the_aiming_message_is_a_small_window_above_the_enemies() {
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
fn the_discard_message_does_not_sit_under_a_lifted_card() {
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
fn the_keys_are_not_written_on_the_combat_screen() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(
        !text.contains("Enter play") && !text.contains("e end turn"),
        "{text}"
    );
}

#[test]
fn the_settings_menu_lists_the_keys_in_a_fight_and_question_mark_opens_it() {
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
fn the_top_bar_shows_the_turn_in_a_fight() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let top = render(&mut app).lines().next().unwrap().to_string();
    assert!(top.contains("Turn 1"), "{top}");
}

#[test]
fn resting_the_mouse_on_an_enemy_explains_it_after_a_pause() {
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
fn enemies_do_not_explain_themselves_while_aiming() {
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
fn relics_in_the_top_bar_explain_themselves() {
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
fn the_gear_and_o_open_the_options_menu() {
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
fn the_options_change_animations_and_tooltip_delay() {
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
fn a_longer_tooltip_delay_waits_longer() {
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
fn the_options_menu_leads_to_abandoning_and_quitting_through_the_dialog() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'o');
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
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
    key(&mut app, KeyCode::Enter); // Quit game
    assert!(app.confirm_quit);
    assert_eq!(app.confirm_sel, ConfirmSel::Yes);
}

#[test]
fn nothing_underneath_reacts_while_the_options_are_open() {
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
fn resting_the_mouse_on_you_lists_your_statuses() {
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
fn a_crowd_of_statuses_wraps_instead_of_being_cut_off() {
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
fn energy_shows_the_count_over_the_usual_and_can_exceed_it() {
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
fn a_relic_that_adds_energy_raises_the_second_number() {
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    let c = &mut app.session.combat.as_mut().unwrap().combat;
    c.relics.push(RelicId::ObsidianCrown);
    c.player.energy = 3;
    assert!(render(&mut app).contains("▐3/4▌"));
}

// ---- the end of the run --------------------------------------------------

fn won_run() -> App {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.stats = gloam_core::score::RunStats {
        rooms: 31,
        enemies: 60,
        elites: 4,
        bosses: 3,
        spent: 0,
        ..Default::default()
    };
    app.session.run.won = true;
    app.session.run.act_complete = true;
    app
}

#[test]
fn the_third_boss_leads_to_a_victory_screen_with_the_score() {
    let mut app = won_run();
    assert_eq!(app.session.screen(), Screen::Victory);
    let text = render(&mut app);
    for want in [
        "VICTORY",
        "Rooms climbed",
        "Enemies killed",
        "Elites killed",
        "Bosses killed",
        "HP left",
        "Speed",
        "Score",
        "Finish the run",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(!text.contains("Keep going"), "endless mode is gone\n{text}");
    assert!(text.contains(&app.score().total.to_string()), "{text}");
}

/// A won run that has earned every bonus.
fn won_run_with_every_bonus() -> App {
    let mut app = won_run();
    let s = &mut app.session.run.stats;
    s.clean_fights = 5;
    s.clean_elites = 1;
    s.clean_bosses = 1;
    s.swift_wins = 6;
    s.close_shaves = 2;
    s.incense_used = 3;
    s.relics_found = 6;
    s.pruned = 2;
    s.spent = 300;
    s.best_turn_damage = 60;
    s.best_turn_cards = 8;
    app
}

#[test]
fn the_victory_screen_lists_the_bonuses_and_keeps_its_menu_at_150_by_40() {
    let mut app = won_run_with_every_bonus();
    let text = render_at(&mut app, 150, 40);
    for want in gloam_core::score::bonus_rules().iter().map(|r| r.label) {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(text.contains(&app.score().total.to_string()), "{text}");
    assert!(text.contains("Finish the run"), "{text}");
    assert!(!text.contains(" more "), "nothing is folded here\n{text}");
}

#[test]
fn a_lost_run_shows_its_bonuses_too() {
    let mut app = won_run_with_every_bonus();
    app.session.run.won = false;
    app.session.run.dead = true;
    app.session.run.hp = 0;
    assert_eq!(app.session.screen(), Screen::GameOver);
    let text = render_at(&mut app, 150, 40);
    for want in ["Flawless fights", "Combo turn", "Relics found", "Main menu"] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(text.contains(&app.score().total.to_string()), "{text}");
}

#[test]
fn the_run_clock_runs_in_a_run_and_stops_when_it_ends() {
    let mut app = won_run();
    app.session.run_ms = 0;
    // On the victory screen the clock is stopped.
    app.tick(5000);
    assert_eq!(app.session.run_ms, 0);
    app.session.run.won = false;
    app.session.run.act_complete = false;
    assert_eq!(app.session.screen(), Screen::Map);
    app.tick(5000);
    assert_eq!(app.session.run_ms, 5000);
    // A faster run scores higher.
    app.session.run.won = true;
    app.session.run_ms = 300_000;
    let fast = app.score().total;
    app.session.run_ms = 1_800_000;
    assert!(fast > app.score().total);
}

#[test]
fn finishing_a_won_run_records_it_and_returns_to_the_menu() {
    let mut app = won_run();
    app.session.run_ms = 600_000;
    let expected = app.score().total;
    render(&mut app);
    // Finish is the first entry (nothing to collect).
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Title);
    assert_eq!(app.session.unsaved.len(), 1);
    let e = &app.session.unsaved[0].entry;
    assert!(e.won && e.score == expected && e.secs == 600 && e.bosses == 3);
    assert_eq!(app.session.scores, vec![e.clone()]);
    assert!(app.session.unsaved[0].score.total == expected);
    let text = render(&mut app);
    assert!(
        text.contains("Best runs") && text.contains(&expected.to_string()),
        "{text}"
    );
}

#[test]
fn leaving_the_victory_screen_any_way_keeps_the_win() {
    let mut app = won_run();
    render(&mut app);
    ch(&mut app, 'q');
    ch(&mut app, 'm'); // Menu
    assert_eq!(app.session.screen(), Screen::Title);
    assert_eq!(app.session.unsaved.len(), 1);
}

#[test]
fn dying_is_scored_too_and_recorded_once() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.stats.rooms = 7;
    app.session.run.stats.enemies = 9;
    app.session.run.dead = true;
    let text = render(&mut app);
    assert_eq!(app.session.screen(), Screen::GameOver);
    assert!(
        text.contains("Rooms climbed") && text.contains("Score"),
        "{text}"
    );
    assert!(
        !text.contains("Speed"),
        "no speed bonus for a lost run\n{text}"
    );
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Up);
    assert_eq!(app.session.unsaved.len(), 1);
    assert!(!app.session.unsaved[0].entry.won);
    assert_eq!(app.session.unsaved[0].entry.score, 7 * 10 + 9 * 3);
}

#[test]
fn the_best_list_keeps_the_top_five() {
    use gloam_core::score::ScoreEntry;
    let mut app = App::main_menu(seed());
    for i in 0..8 {
        app.session.add_score(ScoreEntry {
            seed: format!("SEED-000{i}"),
            won: false,
            score: i * 100,
            secs: 1,
            bosses: 0,
            rooms: 1,
            mode: gloam_core::run::RunMode::Normal,
        });
    }
    assert_eq!(app.session.scores.len(), 5);
    assert_eq!(app.session.scores[0].score, 700);
    let text = render(&mut app);
    assert!(
        text.contains("Best runs") && text.contains("SEED-0007"),
        "{text}"
    );
    assert!(!text.contains("SEED-0002"), "{text}");
}

#[test]
fn block_turns_the_whole_health_bar_blue_with_the_amount_inside() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let p = &mut app.session.combat.as_mut().unwrap().combat.player;
        p.hp = p.max_hp / 2;
        p.block = 7;
    }
    let buf = render_buf(&mut app);
    let text = render(&mut app);
    // Even the missing part of the bar is blue.
    assert!(count_fg(&buf, "░", theme::BLOCK) > 0);
    assert_eq!(count_fg(&buf, "░", theme::HP), 0, "no red left in the bar");
    assert!(count_fg(&buf, "█", theme::BLOCK) > 0);
    assert!(text.contains(" 7 "), "the amount is inside the bar\n{text}");
    // And without block it is the normal color again.
    app.session.combat.as_mut().unwrap().combat.player.block = 0;
    let buf = render_buf(&mut app);
    assert!(count_fg(&buf, "░", theme::HP) > 0);
    assert_eq!(count_fg(&buf, "░", theme::BLOCK), 0);
}

#[test]
fn intents_show_the_damage_number_and_nothing_more() {
    use gloam_core::enemy::EnemyKind;
    use gloam_tui::icons::INTENT_ATTACK;
    let mut app = fight_against(&[EnemyKind::HollowPilgrim, EnemyKind::RotHound]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].intent = gloam_core::enemy::hollow_pilgrim::STRIKE; // 4
        c.enemies[1].intent = gloam_core::enemy::rot_hound::LUNGE; // 3 x2
    }
    let text = render(&mut app);
    assert!(text.contains(&format!("{INTENT_ATTACK} 4")), "{text}");
    assert!(text.contains(&format!("{INTENT_ATTACK} 3x2")), "{text}");
    for name in ["Strike", "Lunge"] {
        assert!(!text.contains(name), "{name}\n{text}");
    }
}

#[test]
fn a_card_that_creates_cards_shows_a_ghost_of_them_in_its_hover() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::SliverStorm, CardId::Cut]);
    ch(&mut app, '1');
    assert!(
        !render(&mut app).contains("Creates"),
        "not before the pause"
    );
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Creates"), "{text}");
    // The ghost is a faded Sliver card.
    // Its name is under the art, and the whole card is faded.
    let buf = render_buf(&mut app);
    let area = buf.area;
    let faded = (0..area.height).any(|y| {
        (0..area.width.saturating_sub(7)).any(|x| {
            let word: String = (x..x + 6).map(|i| buf[(i, y)].symbol()).collect();
            word == "Sliver"
                && buf[(x + 6, y)].symbol() == " "
                && buf[(x, y)].modifier.contains(ratatui::style::Modifier::DIM)
        })
    });
    assert!(faded, "a faded Sliver card\n{text}");
    // A card that creates nothing has no ghost.
    ch(&mut app, '2');
    app.tick(700);
    assert!(!render(&mut app).contains("Creates"));
}

#[test]
fn hovering_an_enemy_says_what_it_intends_in_words() {
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].intent =
        gloam_core::enemy::rot_hound::LUNGE; // 3 x2
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Intends to deal 3 damage 2 times"), "{text}");
    assert!(!text.contains("Lunge"), "{text}");
}

#[test]
fn card_borders_are_the_character_color_or_gray_for_status_cards() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Cut, CardId::Cut, CardId::Sliver]);
    let buf = render_buf(&mut app);
    assert!(count_fg(&buf, "╭", theme::CHARACTER) >= 1);
    assert!(count_fg(&buf, "╭", theme::CARD_GRAY) >= 1);
    // The kind shows in the art, not the border.
    assert_eq!(count_fg(&buf, "╭", theme::ATTACK), 0);
}

#[test]
fn a_dead_enemy_leaves_no_defeated_text() {
    let mut app = fight_against(&[
        gloam_core::enemy::EnemyKind::HollowPilgrim,
        gloam_core::enemy::EnemyKind::RotHound,
    ]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].hp = 0;
    settle(&mut app);
    let text = render(&mut app);
    assert!(!text.contains("defeated"), "{text}");
}

#[test]
fn enemy_portraits_fit_their_panels_and_bosses_have_full_height_art() {
    use gloam_core::enemy::EnemyKind::*;
    use gloam_tui::widgets::enemy_art;
    use ratatui::text::Line;
    for kind in gloam_core::enemy::EnemyKind::ALL {
        let art = enemy_art(kind);
        let heights = match kind {
            MotherMire | Lampwright | Sexton | CairnKing | AshenTempest | SlagTitan => 8..=18,
            // elites are up to 15 rows, everything else up to 11
            DrownedWarden | TwinBell | HexedStag | OssuaryKnight | Mortsafe | Pallbearer
            | Reliquary | Thunderhead | CinderColossus | ObsidianSentinel => 1..=15,
            _ => 1..=11,
        };
        assert!(heights.contains(&art.len()), "{kind:?}: {} rows", art.len());
        for &row in art {
            assert!(Line::raw(row).width() <= 28, "{kind:?}: {row}");
        }
    }
}

#[test]
fn key_words_in_the_intent_hover_are_colored() {
    use gloam_core::enemy::EnemyKind;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].intent =
        gloam_core::enemy::rot_hound::LUNGE;
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let buf = render_buf(&mut app);
    // "damage" is red; the rest of the sentence is plain text.
    assert!(count_fg(&buf, "m", theme::ATTACK) >= 1);

    let mut app = fight_against(&[EnemyKind::BogWisp]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].intent =
        gloam_core::enemy::bog_wisp::FLICKER;
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("gain block"), "{text}");
    let buf = render_buf(&mut app);
    assert!(count_fg(&buf, "k", theme::BLOCK) >= 1);
}

#[test]
fn choices_that_give_a_card_or_relic_show_it_beside_the_option() {
    use gloam_core::ancient::{Boon, Gain};
    use gloam_core::card::CardId;
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    app.session.run.offers = vec![
        Boon::gift(Gain::GainCard(CardId::VenomKiss)),
        Boon::gift(Gain::Relic(RelicId::BloodiedBanner)),
        Boon::gift(Gain::Gold(50)),
    ];
    let card = format!("╭ {} ", CardId::VenomKiss.def().name);
    key(&mut app, KeyCode::Up); // start looking at the first choice
    assert!(!render(&mut app).contains(&card), "not before the pause");
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains(&card), "the card is shown\n{text}");
    // Its explanation comes with it.
    assert!(text.contains("Poison"), "{text}");

    key(&mut app, KeyCode::Down);
    let name = RelicId::BloodiedBanner.name();
    assert_eq!(render(&mut app).matches(name).count(), 1, "waits again");
    app.tick(700);
    let text = render(&mut app);
    assert!(!text.contains(&card), "the card is gone");
    assert_eq!(text.matches(name).count(), 2, "the relic's popup\n{text}");

    // The offers are along the bottom: the popup sits above its tile, not over its text.
    let tags = text.matches(" Gift ").count() + text.matches(" Bargain ").count();
    assert_eq!(tags, 3, "every tile intact\n{text}");
    let lines: Vec<&str> = text.lines().collect();
    let first = lines.iter().position(|l| l.contains(name)).unwrap();
    let last = lines.iter().rposition(|l| l.contains(name)).unwrap();
    assert!(last - first > 3, "popup well above the tile\n{text}");

    // Gold has nothing to show.
    key(&mut app, KeyCode::Down);
    app.tick(700);
    let text = render(&mut app);
    assert!(!text.contains(&card) && text.matches(name).count() == 1);
}

#[test]
fn the_upgrade_preview_can_be_backed_out_of_to_the_grid() {
    let mut app = at_a_rest_site();
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Enter); // the second card
    assert_eq!(app.session.pick_preview, Some(1));
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.pick_preview, None);
    assert!(app.session.picking.is_some(), "still choosing");
    assert_eq!(app.cursor, 1, "on the same card");
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Rest);
}

#[test]
fn the_card_pickers_move_in_a_grid() {
    let mut app = at_a_rest_site();
    ch(&mut app, '2'); // Upgrade a card
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Down);
    assert_eq!(app.cursor, gloam_tui::app::LIB_COLS, "down is a row");
    key(&mut app, KeyCode::Right);
    assert_eq!(app.cursor, gloam_tui::app::LIB_COLS + 1);
    let text = render(&mut app);
    assert!(text.contains("Upgrade which card?"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.pick_preview, Some(gloam_tui::app::LIB_COLS + 1));
}

#[test]
fn the_piles_viewer_has_a_tab_for_each_pile() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'p');
    ch(&mut app, '2');
    assert_eq!(app.session.viewer.tab, 1);
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.session.viewer.tab, 2);
    let text = render(&mut app);
    assert!(
        text.contains("Exhausted (0)") && text.contains("empty"),
        "{text}"
    );
    ch(&mut app, '1');
    let n = app.session.combat.as_ref().unwrap().combat.draw.len();
    let text = render(&mut app);
    assert!(text.contains(&format!("Draw pile ({n})")), "{text}");
}

#[test]
fn intents_are_solid_badges_that_dim_when_your_block_soaks_them_up() {
    use gloam_core::enemy::EnemyKind;
    use gloam_tui::icons::INTENT_ATTACK;
    use ratatui::style::Color;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    app.session.combat.as_mut().unwrap().combat.enemies[0].intent =
        gloam_core::enemy::rot_hound::LUNGE; // 3 x2
    let badge_bg = |app: &mut App| -> Color {
        let buf = render_buf(app);
        let icon = INTENT_ATTACK.to_string();
        let area = buf.area;
        let (x, y) = (0..area.height)
            .flat_map(|y| (0..area.width).map(move |x| (x, y)))
            .find(|&(x, y)| buf[(x, y)].symbol() == icon)
            .expect("the attack badge");
        buf[(x, y)].bg
    };
    let text = render(&mut app);
    assert!(text.contains(&format!("▐ {INTENT_ATTACK} 3x2 ▌")), "{text}");
    let hurting = badge_bg(&mut app);
    assert_ne!(hurting, Color::Reset, "a solid block");
    // Block that covers all six damage mutes it.
    app.session.combat.as_mut().unwrap().combat.player.block = 20;
    let soaked = badge_bg(&mut app);
    let Color::Rgb(r1, ..) = hurting else {
        panic!("{hurting:?}")
    };
    let Color::Rgb(r2, ..) = soaked else {
        panic!("{soaked:?}")
    };
    assert!(r2 < r1, "{soaked:?} should be darker than {hurting:?}");
}

#[test]
fn block_dims_only_the_attacks_it_actually_soaks_up() {
    use gloam_core::enemy::EnemyKind;
    use gloam_tui::icons::INTENT_ATTACK;
    use ratatui::style::Color;
    let mut app = fight_against(&[EnemyKind::RotHound, EnemyKind::RotHound]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].intent = gloam_core::enemy::rot_hound::LUNGE; // 3 x 2 = 6
        c.enemies[1].intent = gloam_core::enemy::rot_hound::LUNGE;
        c.player.block = 6; // exactly the first one
    }
    let buf = render_buf(&mut app);
    let icon = INTENT_ATTACK.to_string();
    let area = buf.area;
    let mut bgs: Vec<(u16, Color)> = (0..area.height)
        .flat_map(|y| (0..area.width).map(move |x| (x, y)))
        .filter(|&(x, y)| buf[(x, y)].symbol() == icon)
        .map(|(x, y)| (x, buf[(x, y)].bg))
        .collect();
    bgs.sort_by_key(|(x, _)| *x);
    assert_eq!(bgs.len(), 2, "two attack badges");
    let red = |c: Color| match c {
        Color::Rgb(r, ..) => r,
        other => panic!("{other:?}"),
    };
    assert!(
        red(bgs[0].1) < red(bgs[1].1),
        "{bgs:?}: the first is soaked, the second hurts"
    );
}

#[test]
fn a_stunned_enemy_shows_that_as_its_intent_not_its_next_move() {
    use gloam_core::enemy::EnemyKind;
    use gloam_core::status::Status;
    use gloam_tui::icons::INTENT_ATTACK;
    let mut app = fight_against(&[EnemyKind::RotHound]);
    {
        let e = &mut app.session.combat.as_mut().unwrap().combat.enemies[0];
        e.intent = gloam_core::enemy::rot_hound::LUNGE;
        e.statuses.add(Status::Stunned, 1);
    }
    let text = render(&mut app);
    assert!(text.contains("Stunned"), "{text}");
    assert!(
        !text.contains(INTENT_ATTACK),
        "its next attack is not shown\n{text}"
    );
    // The hover says so too, instead of describing the move.
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("skip its turn"), "{text}");
    assert!(!text.contains("deal 3 damage"), "{text}");
}

#[test]
fn a_minion_wears_a_minion_label_with_a_hover() {
    use gloam_core::enemy::EnemyKind;
    use gloam_core::status::Status;
    let mut app = fight_against(&[EnemyKind::RotHound, EnemyKind::RotHound]);
    let before = render(&mut app);
    assert!(!before.contains("Minion"), "{before}");
    {
        let e = &mut app.session.combat.as_mut().unwrap().combat.enemies[0];
        e.minion = true;
        e.statuses.add(Status::Minion, 1);
    }
    let text = render(&mut app);
    assert!(
        text.contains("Minion"),
        "the label is on its status row\n{text}"
    );
    hover(&mut app, Hit::Enemy(0));
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("It runs away when the last"), "{text}");
    assert!(text.contains("kill-based relics"), "{text}");
}

#[test]
fn a_run_is_kept_as_it_goes_and_resumes_from_the_main_menu() {
    use gloam_middle::session::SaveOp;
    let mut a = App::new(seed());
    into_fight(&mut a);
    let hand = a.session.combat.as_ref().unwrap().combat.hand.clone();
    let fights = a.session.run.fights;
    let saved = match a.session.take_pending_save() {
        Some(SaveOp::Write(s)) => *s,
        other => panic!("{other:?}"),
    };
    // A fight is saved as it was before it began, so it starts over.
    assert_eq!(saved.run.fights, fights - 1);
    let saved: gloam_middle::save::SavedRun =
        serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();

    let mut b = App::main_menu(Seed::from_bits(99));
    b.session.resume = Some(saved);
    let text = render(&mut b);
    assert!(text.contains("Continue run"), "{text}");
    assert!(text.contains("Start new run"), "{text}");
    assert!(text.contains("replaces the saved run"), "{text}");
    key(&mut b, KeyCode::Enter); // Continue run
    assert_eq!(b.session.screen(), Screen::Combat);
    assert_eq!(b.session.run.seed, seed());
    assert_eq!(b.session.run.fights, fights);
    assert_eq!(
        b.session.combat.as_ref().unwrap().combat.hand,
        hand,
        "the same fight, with the same draws"
    );
    assert!(b.session.resume.is_none());
}

#[test]
fn the_saved_run_follows_the_run_and_goes_when_it_ends() {
    use gloam_middle::session::SaveOp;
    let mut app = App::new(seed());
    into_fight(&mut app);
    assert!(matches!(app.session.pending_save(), Some(SaveOp::Write(_))));
    // Dying clears it.
    app.session.combat.as_mut().unwrap().combat.phase = Phase::Lost;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::GameOver);
    assert!(matches!(app.session.pending_save(), Some(SaveOp::Clear)));
    // Leaving one for the menu keeps it, for Continue.
    let mut app = App::new(seed());
    app.session.drop_pending_save();
    ch(&mut app, 'q');
    ch(&mut app, 'm');
    assert!(matches!(app.session.pending_save(), Some(SaveOp::Write(_))));
    assert!(app.session.resume.is_some());
    // Starting another puts a new one in its place.
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert!(matches!(app.session.pending_save(), Some(SaveOp::Write(_))));
}

#[test]
fn a_menu_without_a_saved_run_has_no_continue() {
    let mut app = App::main_menu(seed());
    let text = render(&mut app);
    assert!(!text.contains("Continue run"), "{text}");
    assert!(text.contains("Start run"), "{text}");
}

fn at_a_shop() -> App {
    use gloam_core::run::Room;
    use gloam_core::seed::Stream;
    use gloam_core::shop::Shop;
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.gold = 400;
    let mut rng = seed().stream_n(Stream::Shop, 1);
    app.session.run.room = Some(Room::Shop(Shop::roll(
        gloam_core::character::Character::Haunter,
        &app.session.run.relics,
        0,
        2,
        0,
        &mut rng,
    )));
    assert_eq!(app.session.screen(), Screen::Shop);
    app
}

/// Look at entry `index` long enough for its explanation to show.
fn look_at(app: &mut App, index: usize) {
    app.cursor = index.saturating_sub(1);
    key(app, KeyCode::Right);
    assert_eq!(app.cursor, index);
    app.tick(1000);
}

fn entry_index(app: &App, choice: gloam_middle::command::Command) -> usize {
    app.session
        .entries()
        .iter()
        .position(|e| e.choice == choice)
        .unwrap()
}

#[test]
fn the_shop_is_a_stage_with_the_player_the_stock_and_a_register() {
    let mut app = at_a_shop();
    let text = render(&mut app);
    for want in [
        "The Peddler",
        "Remove a card",
        "spent at shops",
        "Leave",
        "400 gold",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    // Everything on offer can be pointed at.
    let regions = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::Choice(_)))
        .count();
    assert_eq!(regions, app.session.entries().len());
}

#[test]
fn the_marked_down_card_says_sale_and_shows_what_it_was() {
    let mut app = at_a_shop();
    let (now, was) = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => {
            let sale: Vec<_> = s.cards.iter().filter(|c| c.was.is_some()).collect();
            assert_eq!(sale.len(), 1, "one card is marked down");
            (sale[0].price, sale[0].was.unwrap())
        }
        _ => unreachable!(),
    };
    let text = render(&mut app);
    assert_eq!(text.matches("SALE").count(), 1, "{text}");
    assert!(text.contains(&format!(" {was}")), "{text}");
    assert!(text.contains(&now.to_string()), "{text}");
}

#[test]
fn what_is_bought_counts_on_the_register() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    assert_eq!(app.session.run.stats.spent, 0);
    let price = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => s.cards[0].price,
        _ => unreachable!(),
    };
    let at = entry_index(&app, Command::BuyCard(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.stats.spent as i32, price);
    let text = render(&mut app);
    assert!(text.contains(&price.to_string()), "{text}");
    assert!(text.contains("SOLD"), "{text}");
}

#[test]
fn the_shop_sells_incense_beside_the_rest_and_it_goes_in_a_slot() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let (name, price) = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => (s.incense[0].item.name(), s.incense[0].price),
        _ => unreachable!(),
    };
    let text = render(&mut app);
    assert!(text.contains(name), "{name} missing\n{text}");
    let at = entry_index(&app, Command::BuyIncense(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 400 - price);
    assert!(app.session.run.incense[0].is_some());
    assert!(render(&mut app).contains("SOLD"));
    // A bought incense is in the top bar: one slot is no longer dashed.
    let bar = render(&mut app).lines().next().unwrap().to_string();
    assert_eq!(bar.matches('◌').count(), 2, "{bar}");
}

#[test]
fn resting_the_mouse_on_the_shops_incense_explains_it_and_shows_the_price() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let (item, price) = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => (s.incense[0].item, s.incense[0].price),
        _ => unreachable!(),
    };
    let at = entry_index(&app, Command::BuyIncense(0));
    hover(&mut app, Hit::Choice(at));
    let before = render(&mut app);
    // A gray card named "Blood Price" may be on the shelf: count the tooltip's label.
    let labels = before.matches("Price").count();
    app.tick(1000);
    let text = render(&mut app);
    assert!(
        text.matches("Price").count() > labels,
        "not before a pause\n{before}"
    );
    let first_words = item.description().split_whitespace().next().unwrap();
    assert!(text.contains(first_words), "{first_words}\n{text}");
    assert!(text.contains("Price"), "{text}");
    assert!(text.contains(&price.to_string()), "{text}");
}

fn shop_of(app: &App) -> gloam_core::shop::Shop {
    match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => s.clone(),
        _ => unreachable!(),
    }
}

fn region_of(app: &App, choice: gloam_middle::command::Command) -> ratatui::layout::Rect {
    let at = entry_index(app, choice);
    app.hits
        .iter()
        .find(|h| h.hit == Hit::Choice(at))
        .unwrap_or_else(|| panic!("no region for {choice:?}"))
        .rect
}

#[test]
fn the_shop_draws_two_gray_cards_below_the_cards_next_to_the_incense() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let shop = shop_of(&app);
    assert_eq!(shop.gray.len(), 2);
    let text = render(&mut app);
    let card = region_of(&app, Command::BuyCard(0));
    let incense = region_of(&app, Command::BuyIncense(1));
    let reg = region_of(&app, Command::Register);
    let mut last_right = incense.x + incense.width;
    for (i, g) in shop.gray.iter().enumerate() {
        let r = region_of(&app, Command::BuyGray(i));
        assert!(r.y >= card.y + card.height, "{r:?} is below the cards");
        assert_eq!(r.y, incense.y, "{r:?} is on the incense row");
        assert!(r.x >= last_right, "{r:?} is beside the incense");
        assert!(r.x + r.width <= reg.x, "{r:?} stays clear of the register");
        last_right = r.x + r.width;
        let name = g.item.def().display_name();
        let first = name.split_whitespace().next().unwrap();
        assert!(text.contains(first), "{name} missing\n{text}");
        assert!(text.contains(&g.price.to_string()), "{}\n{text}", g.price);
        assert!(!text.contains(&format!("SALE {}", g.price)));
    }
    // Buying one leaves a sold slot, and the other still for sale.
    let price = shop.gray[0].price;
    app.cursor = entry_index(&app, Command::BuyGray(0));
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 400 - price);
    assert_eq!(app.session.run.deck.last(), Some(&shop.gray[0].item));
    let after = render(&mut app);
    assert!(after.contains("SOLD"), "{after}");
    assert!(after.contains(&shop.gray[1].price.to_string()), "{after}");
}

#[test]
fn four_gray_cards_still_fit_before_the_register() {
    use gloam_core::seed::Stream;
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let mut rng = seed().stream_n(Stream::Shop, 1);
    app.session.run.room = Some(gloam_core::run::Room::Shop(gloam_core::shop::Shop::roll(
        gloam_core::character::Character::Haunter,
        &app.session.run.relics,
        0,
        4,
        40,
        &mut rng,
    )));
    render(&mut app);
    let reg = region_of(&app, Command::Register);
    let mut last = 0;
    for i in 0..4 {
        let r = region_of(&app, Command::BuyGray(i));
        assert!(r.x >= last && r.x + r.width <= reg.x, "{r:?} vs {reg:?}");
        last = r.x + r.width;
    }
}

#[test]
fn resting_the_mouse_on_a_shops_gray_card_shows_the_card_and_its_price() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let g = shop_of(&app).gray[1];
    let at = entry_index(&app, Command::BuyGray(1));
    hover(&mut app, Hit::Choice(at));
    let before = render(&mut app);
    app.tick(1000);
    let text = render(&mut app);
    assert_ne!(text, before, "a pause shows the card's tooltip");
    let desc = g.item.def().description();
    let word = desc.split_whitespace().next().unwrap();
    assert!(text.contains(word), "{word}\n{text}");
    assert!(text.contains(&g.price.to_string()), "{text}");
}

#[test]
fn held_incense_keep_their_own_color_in_the_top_bar() {
    use gloam_core::incense::IncenseId;
    let mut app = into_a_fight_app();
    app.session.combat.as_mut().unwrap().combat.incense =
        [Some(IncenseId::Stone), Some(IncenseId::Hex), None];
    let buf = render_buf(&mut app);
    for id in [IncenseId::Stone, IncenseId::Hex] {
        let icon = gloam_tui::icons::incense(id).to_string();
        assert!(
            count_fg(&buf, &icon, theme::incense_color(id)) >= 1,
            "{id:?} lost its color"
        );
    }
    assert_ne!(
        theme::incense_color(IncenseId::Stone),
        theme::incense_color(IncenseId::Hex)
    );
}

#[test]
fn outside_a_fight_only_the_incense_that_can_be_burned_keep_their_color() {
    use gloam_core::incense::IncenseId;
    let mut app = at_a_shop();
    app.session.run.gain_incense(IncenseId::Life).unwrap();
    app.session.run.gain_incense(IncenseId::Hex).unwrap();
    let buf = render_buf(&mut app);
    let icon = |id| gloam_tui::icons::incense(id).to_string();
    assert!(
        count_fg(
            &buf,
            &icon(IncenseId::Life),
            theme::incense_color(IncenseId::Life)
        ) >= 1
    );
    assert!(count_fg(&buf, &icon(IncenseId::Hex), theme::DIM) >= 1);
}

fn into_a_fight_app() -> App {
    let mut app = App::new(seed());
    into_fight(&mut app);
    app
}

#[test]
fn the_incense_menu_hangs_under_its_incense_in_the_top_bar() {
    use gloam_core::incense::IncenseId;
    let mut app = at_a_shop();
    app.session.run.gain_incense(IncenseId::Stone).unwrap();
    app.session.run.gain_incense(IncenseId::Hex).unwrap();
    render(&mut app);
    let (ix, _) = center_of(&app, Hit::Incense(1));
    key(&mut app, KeyCode::F(2));
    assert!(app.incense_menu.is_some());
    let text = render(&mut app);
    assert!(text.contains("Hex Incense"), "{text}");
    // Every row of the menu is up by the top bar and the incense it belongs to, not in the
    // middle of the screen.
    let rows: Vec<_> = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::IncenseRow(_)))
        .map(|h| h.rect)
        .collect();
    assert!(rows.len() >= 2, "{rows:?}");
    for r in &rows {
        assert!(r.y <= 12, "{r:?} is not by the top bar");
        assert!(r.x <= ix, "{r:?} should start at the incense");
        assert!(r.width <= 40, "{r:?} should be small");
    }
    // It still works: the mouse picks a row, and Esc goes back.
    key(&mut app, KeyCode::Esc);
    assert!(app.incense_menu.is_none());
}

#[test]
fn a_shop_will_not_sell_incense_to_a_full_belt() {
    use gloam_core::incense::IncenseId;
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    for id in [IncenseId::Stone, IncenseId::Life, IncenseId::Hex] {
        app.session.run.gain_incense(id).unwrap();
    }
    let at = entry_index(&app, Command::BuyIncense(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 400);
    assert!(
        app.session
            .notice
            .as_deref()
            .unwrap()
            .contains("incense is full")
    );
    // Discard from the shop screen, then it sells.
    key(&mut app, KeyCode::F(3));
    assert!(app.incense_menu.is_some());
    key(&mut app, KeyCode::Char('d'));
    assert_eq!(app.session.run.incense[2], None);
    app.cursor = entry_index(&app, Command::BuyIncense(0));
    key(&mut app, KeyCode::Enter);
    assert!(app.session.run.incense[2].is_some());
}

#[test]
fn looking_at_the_register_prints_a_receipt() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    app.session.run.stats.spent = 120;
    let register = entry_index(&app, Command::Register);
    app.cursor = register - 1;
    key(&mut app, KeyCode::Right);
    let text = render(&mut app);
    assert!(!text.contains("THE  PEDDLER"), "not before a pause\n{text}");
    app.tick(1000);
    let text = render(&mut app);
    for want in [
        "THE  PEDDLER",
        "Bought here",
        "This shop",
        "All shops",
        "120",
        "Gold left",
        "400",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    // Using the register does nothing.
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 400);
}

#[test]
fn the_receipt_lists_what_was_bought_here() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::BuyCard(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    let name = app.session.run.deck.last().unwrap().def().display_name();
    let at = entry_index(&app, Command::Register);
    look_at(&mut app, at);
    let text = render(&mut app);
    assert!(text.contains(&name), "{name} missing\n{text}");
}

#[test]
fn looking_at_card_removal_shows_its_price_and_what_comes_next() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::ShopRemoval);
    look_at(&mut app, at);
    let text = render(&mut app);
    for want in [
        "Pay to remove a card",
        "Price",
        "75",
        "costs 25 more",
        "100",
        "Removed so far this run: 0",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    assert!(!text.contains("You have"), "{text}");
}

/// The shop's removal picker, open and drawn.
fn at_the_removal_picker() -> App {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    app.cursor = entry_index(&app, Command::ShopRemoval);
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.picking,
        Some(gloam_middle::session::Pick::ShopRemoval)
    );
    render(&mut app);
    app
}

#[test]
fn clicking_a_card_to_remove_only_selects_it_and_confirm_removes_it() {
    let mut app = at_the_removal_picker();
    let (deck, gold) = (app.session.run.deck.len(), app.session.run.gold);
    let before = app.hits.len();
    assert!(app.session.removal_selected().is_none());
    assert!(
        !app.session.entries().iter().any(|e| e.title == "Confirm"),
        "no Confirm before a card is marked"
    );
    assert!(before > 0);
    click_hit(&mut app, Hit::Choice(1));
    assert_eq!(app.session.removal_selected(), Some(1));
    assert_eq!(
        (app.session.run.deck.len(), app.session.run.gold),
        (deck, gold)
    );
    let text = render(&mut app);
    assert!(
        text.contains("Confirm") && text.contains("Remove "),
        "{text}"
    );
    // Clicking the marked card again does not remove it.
    click_hit(&mut app, Hit::Choice(1));
    assert_eq!(app.session.removal_selected(), Some(1));
    assert_eq!(app.session.run.deck.len(), deck);
    // The Confirm button is a click target, and removes it for the price.
    render(&mut app);
    click_hit(&mut app, Hit::Choice(deck));
    assert_eq!(app.session.run.deck.len(), deck - 1);
    assert_eq!(app.session.run.gold, gold - 75);
    assert!(app.session.picking.is_none());
}

#[test]
fn clicking_another_card_moves_the_removal_selection() {
    let mut app = at_the_removal_picker();
    let deck = app.session.run.deck.len();
    click_hit(&mut app, Hit::Choice(1));
    render(&mut app);
    click_hit(&mut app, Hit::Choice(3));
    assert_eq!(app.session.removal_selected(), Some(3));
    assert_eq!(app.session.run.deck.len(), deck);
}

#[test]
fn enter_confirms_a_marked_card_and_cancel_leaves_the_deck_alone() {
    let mut app = at_the_removal_picker();
    let (deck, gold) = (app.session.run.deck.len(), app.session.run.gold);
    key(&mut app, KeyCode::Enter); // marks the first card
    assert_eq!(app.session.removal_selected(), Some(0));
    key(&mut app, KeyCode::Esc); // unmarks
    assert_eq!(app.session.removal_selected(), None);
    assert!(app.session.picking.is_some());
    key(&mut app, KeyCode::Esc); // leaves
    assert!(app.session.picking.is_none());
    assert_eq!(
        (app.session.run.deck.len(), app.session.run.gold),
        (deck, gold)
    );
    // Again: Enter, Enter removes.
    app.cursor = entry_index(&app, gloam_middle::command::Command::ShopRemoval);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.deck.len(), deck - 1);
    assert_eq!(app.session.run.gold, gold - 75);
}

#[test]
fn looking_at_a_relic_shows_what_it_does_and_what_you_lack() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    app.session.run.gold = 10;
    let relic = match &app.session.run.room {
        Some(gloam_core::run::Room::Shop(s)) => s.relics[0],
        _ => unreachable!(),
    };
    let at = entry_index(&app, Command::BuyRelic(0));
    look_at(&mut app, at);
    let text = render(&mut app);
    assert!(text.contains(relic.item.name()), "{text}");
    assert!(text.contains("Price"), "{text}");
    assert!(
        text.contains(&format!("Short by {} gold", relic.price - 10)),
        "{text}"
    );
    assert!(!text.contains("You have"), "{text}");
}

#[test]
fn the_shop_can_be_pointed_at_and_clicked() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    render(&mut app);
    let leave = entry_index(&app, Command::Leave);
    click_hit(&mut app, Hit::Choice(leave));
    assert_eq!(app.session.screen(), Screen::Map);
}

/// The color of the cell at (x, y) after drawing.
fn fg_at(app: &mut App, x: u16, y: u16) -> Color {
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    terminal.backend().buffer()[(x, y)].fg
}

/// The top left corner of hand card `i`: the first cell of its frame.
fn hand_corner(app: &mut App, i: usize) -> (u16, u16) {
    render(app);
    let r = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Card(i))
        .expect("a hand card")
        .rect;
    (r.x, r.y)
}

#[test]
fn discarding_is_loudly_not_playing() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let (x, y) = hand_corner(&mut app, 1);
    assert_ne!(fg_at(&mut app, x, y), theme::BAD);
    app.session.combat.as_mut().unwrap().combat.phase = Phase::Discarding { count: 1 };
    let text = render(&mut app);
    assert!(
        text.contains("DISCARD") && text.contains("not a play"),
        "{text}"
    );
    assert_eq!(
        fg_at(&mut app, x, y),
        theme::BAD,
        "the hand has red frames while discarding"
    );
}

#[test]
fn aiming_a_card_dims_the_rest_of_the_hand() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let ui = app.session.combat.as_mut().unwrap();
        ui.combat.hand[0].id = gloam_core::card::CardId::Cut;
        ui.select(0);
    }
    key(&mut app, KeyCode::Enter);
    assert!(app.session.combat.as_ref().unwrap().targeting.is_some());
    let (x, y) = hand_corner(&mut app, 1);
    let text = render(&mut app);
    assert!(text.contains("AIMING"), "{text}");
    assert_eq!(fg_at(&mut app, x, y), theme::DIM);
}

#[test]
fn the_map_can_be_looked_at_from_anywhere_in_a_run() {
    // A shop, a rest site and a fight.
    for mut app in [at_a_shop(), at_a_rest_site(), {
        let mut a = App::new(seed());
        into_fight(&mut a);
        a
    }] {
        let text = render(&mut app);
        assert!(text.contains("Map"), "{text}");
        click_hit(&mut app, Hit::MapButton);
        assert_eq!(app.session.viewer.open, Some(gloam_tui::app::Overlay::Map));
        let text = render(&mut app);
        assert!(text.contains("The map, act 1"), "{text}");
        assert!(text.contains("Legend"), "{text}");
        // Looking doesn't walk: there is nothing to click on it.
        assert!(!app.hits.iter().any(|h| matches!(h.hit, Hit::Node(_))));
        key(&mut app, KeyCode::Esc);
        assert_eq!(app.session.viewer.open, None);
        // `m` does the same as the button, and again closes it.
        ch(&mut app, 'm');
        assert_eq!(app.session.viewer.open, Some(gloam_tui::app::Overlay::Map));
        ch(&mut app, 'm');
        assert_eq!(app.session.viewer.open, None);
    }
}

#[test]
fn a_shop_that_was_left_can_be_gone_back_into() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::BuyCard(0));
    app.cursor = at;
    key(&mut app, KeyCode::Enter);
    let spent = app.session.run.stats.spent;
    let leave = entry_index(&app, Command::Leave);
    app.cursor = leave;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(text.contains("You left the shop"), "{text}");
    assert!(text.contains("go back in"), "{text}");

    key(&mut app, KeyCode::Char('r'));
    assert_eq!(app.session.screen(), Screen::Shop);
    assert_eq!(app.session.run.stats.spent, spent);
    let text = render(&mut app);
    assert!(
        text.contains("SOLD"),
        "what was bought stays bought\n{text}"
    );
}

#[test]
fn going_back_in_works_with_the_mouse_too() {
    use gloam_middle::command::Command;
    let mut app = at_a_rest_site();
    let leave = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::Leave)
        .unwrap();
    app.cursor = leave;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
    render(&mut app);
    click_hit(&mut app, Hit::Return);
    assert_eq!(app.session.screen(), Screen::Rest);
}

#[test]
fn the_way_back_closes_when_the_next_room_is_entered() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let leave = entry_index(&app, Command::Leave);
    app.cursor = leave;
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter); // the first node on offer
    assert!(app.session.run.left_room.is_none());
    assert_ne!(app.session.screen(), Screen::Map);
    key(&mut app, KeyCode::Char('r'));
    assert_ne!(app.session.screen(), Screen::Shop);
}

#[test]
fn using_a_rest_site_leaves_nothing_to_go_back_to() {
    let mut app = at_a_rest_site();
    app.session.run.hp = 10;
    key(&mut app, KeyCode::Enter); // Rest
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render(&mut app);
    assert!(!text.contains("You left"), "{text}");
    key(&mut app, KeyCode::Char('r'));
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn relics_you_cannot_afford_are_grayed_out_like_the_cards() {
    use gloam_middle::command::Command;
    let mut app = at_a_shop();
    let at = entry_index(&app, Command::BuyRelic(0));
    // Somewhere else, so the relic isn't highlighted.
    app.cursor = 0;
    render(&mut app);
    let rect = app
        .hits
        .iter()
        .find(|h| h.hit == Hit::Choice(at))
        .unwrap()
        .rect;
    // The top left corner of its tile.
    let corner = (rect.x, rect.y);
    let can = fg_at(&mut app, corner.0, corner.1);
    assert_ne!(can, theme::DIM);
    app.session.run.gold = 1;
    let cannot = fg_at(&mut app, corner.0, corner.1);
    assert_eq!(cannot, theme::DIM);
}

#[test]
fn the_deck_can_be_sorted_and_filtered() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    ch(&mut app, 'd');
    let all = app.overlay_len();
    assert_eq!(all, app.session.run.deck.len());
    let text = render(&mut app);
    for want in ["Sort: Default", "Type: All", "Rarity: All"] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
    // Type: attacks only.
    ch(&mut app, 'f');
    let attacks = app.overlay_cards();
    assert!(!attacks.is_empty() && attacks.len() < all);
    assert!(
        attacks
            .iter()
            .all(|c| c.def().kind == gloam_core::card::CardKind::Attack)
    );
    assert!(render(&mut app).contains("Type: Attack"));
    // Sorted by name.
    ch(&mut app, 's');
    let names: Vec<_> = app
        .overlay_cards()
        .iter()
        .map(|c| c.id.def().name)
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
    // The filters are the deck's own: closing and reopening keeps them.
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'd');
    assert_eq!(app.overlay_len(), attacks.len());
}

#[test]
fn the_deck_filters_work_with_the_mouse() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    ch(&mut app, 'd');
    render(&mut app);
    click_hit(&mut app, Hit::View(1));
    assert!(app.session.viewer.view.kind.is_some());
    render(&mut app);
    click_hit(&mut app, Hit::View(2));
    assert!(app.session.viewer.view.rarity.is_some());
}

#[test]
fn the_piles_are_not_filtered_and_do_not_show_their_order() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'p');
    let text = render(&mut app);
    assert!(!text.contains("Sort:"), "{text}");
    ch(&mut app, 'f');
    assert_eq!(app.session.viewer.view.kind, None);
    let names: Vec<_> = app
        .overlay_cards()
        .iter()
        .map(|c| c.id.def().name)
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted, "listed by name, not in draw order");
}

fn press_filter(app: &mut App, group: usize, item: usize) {
    if app.session.library.focus != gloam_tui::app::LibFocus::Filters {
        ch(app, 'f');
    }
    let at = app
        .lib_filter_items()
        .iter()
        .position(|&x| x == (group, item))
        .expect("a filter item");
    key(app, KeyCode::Home);
    for _ in 0..at {
        key(app, KeyCode::Down);
    }
    key(app, KeyCode::Enter);
}

#[test]
fn the_library_cards_can_be_sorted_and_filtered() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    let all = app.library_len();
    let text = render(&mut app);
    assert!(
        text.contains("Filters") && text.contains("(•) Default"),
        "{text}"
    );
    // Starter cards only.
    press_filter(&mut app, 2, 0);
    assert!(app.library_len() < all);
    assert!(render(&mut app).contains("[✓] Starter"));
    // Nothing is selected past the end of the shorter list, and a new filter starts the
    // list from the top again.
    ch(&mut app, 'f');
    key(&mut app, KeyCode::End);
    assert!(app.session.library.cursor < app.library_len());
    assert!(app.session.library.scroll * 5 <= app.session.library.cursor);
    press_filter(&mut app, 2, 3);
    assert_eq!(
        (app.session.library.cursor, app.session.library.scroll),
        (0, 0)
    );
    press_filter(&mut app, 2, 3);
    press_filter(&mut app, 2, 3);
    // Sorting by name changes the order, not the number.
    let n = app.library_len();
    press_filter(&mut app, 0, 1);
    assert_eq!(app.session.library.cards.sort.name(), "Name");
    assert_eq!(app.library_len(), n);
    ch(&mut app, 'c');
    assert_eq!(app.library_len(), all);
    assert_eq!(
        app.session.library.cards.sort.name(),
        "Name",
        "a sort is not a filter"
    );
    // The other tabs have their own columns.
    ch(&mut app, '2');
    let text = render(&mut app);
    assert!(
        text.contains("Belongs to") && !text.contains("(•) Name"),
        "{text}"
    );
}

#[test]
fn pointing_at_a_room_lights_the_way_to_it_even_when_it_is_out_of_reach() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    render(&mut app);
    let run = &app.session.run;
    // A room two floors up: not clickable, but reachable.
    let far = run
        .available_nodes()
        .iter()
        .flat_map(|&a| run.map.node(a).next.clone())
        .flat_map(|b| run.map.node(b).next.clone())
        .next()
        .expect("a room two floors up");
    let path = gloam_tui::view::map::path_to(run, far);
    assert!(path.len() >= 3, "{path:?}");
    let (x, y) = center_of(&app, Hit::MapNode(far));
    assert!(app.hits.iter().all(|h| h.hit != Hit::Node(usize::MAX)));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.map_hover, Some(far));
    // It is a peek, in its own color; a room you can pick is the usual yellow.
    let buf = render_buf(&mut app);
    assert_eq!(buf[(x, y)].bg, gloam_tui::theme::PEEK);
    let near = app.session.run.available_nodes()[0];
    let (nx, ny) = center_of(&app, Hit::MapNode(near));
    mouse(&mut app, MouseEventKind::Moved, nx, ny);
    let buf = render_buf(&mut app);
    assert_eq!(buf[(nx, ny)].bg, gloam_tui::theme::SELECT);
    mouse(&mut app, MouseEventKind::Moved, x, y);
    render(&mut app);
    // Clicking it does nothing.
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), x, y);
    assert_eq!(app.session.screen(), Screen::Map);
    // Moving off clears it.
    mouse(&mut app, MouseEventKind::Moved, 0, 0);
    assert_eq!(app.map_hover, None);
}

#[test]
fn a_room_behind_you_lights_only_itself() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    let start = app.session.run.available_nodes()[0];
    let path = gloam_tui::view::map::path_to(&app.session.run, start);
    assert!(path.contains(&start));
    app.session.run.position = Some(start);
    app.session.run.visited.push(start);
    let other = app
        .session
        .run
        .map
        .nodes
        .iter()
        .position(|n| n.floor == 0)
        .unwrap();
    assert_eq!(
        gloam_tui::view::map::path_to(&app.session.run, other),
        vec![other]
    );
}

// ---- run history -----------------------------------------------------------

fn summary(id: i64, seed: &str, won: bool, score: i64) -> gloam_middle::save::RunSummary {
    gloam_middle::save::RunSummary {
        id,
        finished_at: 1_766_052_120 + id * 86_400,
        seed: seed.to_string(),
        won,
        score,
        secs: 600 + id as u64,
        act: 2,
        rooms: 20,
        enemies: 9,
        elites: 1,
        bosses: 1,
        hp: 12,
        max_hp: 70,
        gold: 33,
        mode: gloam_core::run::RunMode::Normal,
        lines: vec![("Rooms climbed".into(), "20 x 10".into(), 200)],
        deck: vec![
            ("Cut".into(), false),
            ("Cut".into(), false),
            ("Sting".into(), true),
        ],
        relics: vec!["Hollow Lantern".into()],
        log: Default::default(),
        rules: String::new(),
        rules_rev: 0,
    }
}

/// The main menu with the history open, and these runs in it (oldest first).
fn at_history(runs: Vec<gloam_middle::save::RunSummary>) -> App {
    use gloam_middle::command::Command;
    let mut app = App::main_menu(seed());
    render(&mut app);
    app.cursor = entry_index(&app, Command::OpenHistory);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::History);
    assert!(app.session.history_wanted, "asks for the runs to be read");
    app.set_history(runs);
    assert!(!app.session.history_wanted);
    app
}

fn some_runs() -> Vec<gloam_middle::save::RunSummary> {
    vec![
        summary(1, "AAAA-1111", false, 50),
        summary(2, "BBBB-2222", true, 900),
        summary(3, "AAAA-3333", true, 700),
    ]
}

#[test]
fn the_main_menu_opens_the_run_history_and_it_comes_back() {
    let mut app = at_history(some_runs());
    let text = render(&mut app);
    assert!(text.contains("Run history"), "{text}");
    for seed in ["AAAA-1111", "BBBB-2222", "AAAA-3333"] {
        assert!(text.contains(seed), "{seed} missing\n{text}");
    }
    // Newest first, and the selected run is explained.
    assert!(text.find("AAAA-3333") < text.find("BBBB-2222"), "{text}");
    assert!(
        text.contains("Rooms climbed") && text.contains("Sting+"),
        "{text}"
    );
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Title);
}

#[test]
fn a_run_with_every_bonus_still_shows_its_relics_and_deck_in_the_history() {
    let mut run = summary(1, "AAAA-1111", true, 1500);
    let rules = gloam_core::score::bonus_rules();
    run.lines = [
        "Rooms climbed",
        "Enemies killed",
        "Elites killed",
        "Bosses killed",
        "Victory",
        "HP left",
        "Speed",
    ]
    .iter()
    .map(|l| (l.to_string(), "1 x 1".to_string(), 10))
    .chain(
        rules
            .iter()
            .map(|r| (r.label.to_string(), "2 x 3".to_string(), 6)),
    )
    .collect();
    let mut app = at_history(vec![run]);
    let text = render_at(&mut app, 150, 40);
    for r in &rules {
        assert!(text.contains(r.label), "{}\n{text}", r.label);
    }
    assert!(
        text.contains("Hollow Lantern") && text.contains("Sting+"),
        "{text}"
    );
}

#[test]
fn the_history_detail_has_a_run_log_section() {
    use gloam_core::card::CardId;
    use gloam_core::rewards::RoomKind;
    use gloam_core::run::{Act, LogEntry};
    let log = vec![LogEntry::Fight {
        k: RoomKind::Normal,
        e: None,
        a: vec![
            Act::Play(0, CardId::Cut, Some(0)),
            Act::Play(1, CardId::Cut, Some(0)),
            Act::EndTurn,
        ],
        t: 2,
    }];
    let mut with = summary(1, "AAAA-1111", true, 900);
    with.log = gloam_middle::save::LogBrief::of(&log, true);
    let mut app = at_history(vec![with.clone()]);
    let text = render_at(&mut app, 150, 40);
    for want in [
        "Run log",
        "1 fights, 2 turns, 2 cards played",
        "Most played: Cut x2",
        "Replayable: yes",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    // A run kept before logs says so; one whose log was let go of is not replayable.
    let mut app = at_history(vec![summary(2, "BBBB-2222", true, 5)]);
    assert!(render(&mut app).contains("No log kept for this run."));
    with.log = with.log.forgotten();
    let mut app = at_history(vec![with]);
    assert!(render(&mut app).contains("Replayable: no"));
}

#[test]
fn quick_runs_are_tagged_in_the_history() {
    let mut normal = at_history(some_runs());
    assert!(!render(&mut normal).contains("Quick"));
    let mut runs = some_runs();
    runs[1].mode = gloam_core::run::RunMode::Quick; // BBBB-2222, the middle one
    let mut app = at_history(runs);
    let text = render(&mut app);
    let tagged: Vec<&str> = text.lines().filter(|l| l.contains("Quick")).collect();
    assert_eq!(tagged.len(), 1, "{text}");
    assert!(tagged[0].contains("BBBB-2222"), "{text}");
}

#[test]
fn an_empty_history_says_so() {
    let mut app = at_history(Vec::new());
    assert!(render(&mut app).contains("No runs yet"));
}

#[test]
fn the_history_can_be_sorted_and_filtered() {
    let mut app = at_history(some_runs());
    ch(&mut app, 'f'); // won only
    assert_eq!(app.session.history_runs().len(), 2);
    assert!(render(&mut app).contains("Result: Won"));
    ch(&mut app, 's'); // oldest first
    assert_eq!(app.session.history_runs()[0].id, 2);
    ch(&mut app, 'f'); // died only
    assert_eq!(app.session.history_runs().len(), 1);
    ch(&mut app, 'x');
    assert_eq!(app.session.history_runs().len(), 3);
    ch(&mut app, '/');
    for c in "zzzz".chars() {
        ch(&mut app, c); // no seed contains this
    }
    key(&mut app, KeyCode::Enter);
    assert!(app.session.history_runs().is_empty());
    assert!(render(&mut app).contains("No run matches"));
}

#[test]
fn the_history_can_be_searched_by_seed() {
    let mut app = at_history(some_runs());
    ch(&mut app, '/');
    // While typing, letters are text, not commands.
    for c in "aaaa".chars() {
        ch(&mut app, c);
    }
    assert_eq!(app.session.history_runs().len(), 2);
    key(&mut app, KeyCode::Backspace);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.history.view.search, "AAA");
    assert!(!app.session.history.searching);
    ch(&mut app, '/');
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.history.view.search, "");
    assert_eq!(app.session.screen(), Screen::History);
}

#[test]
fn the_history_scrolls_through_many_runs() {
    let runs: Vec<_> = (1..=100)
        .map(|i| summary(i, &format!("SEED-{i:04}"), i % 2 == 0, i))
        .collect();
    let mut app = at_history(runs);
    let text = render(&mut app);
    assert!(
        text.contains("SEED-0100") && !text.contains("SEED-0010"),
        "{text}"
    );
    key(&mut app, KeyCode::End);
    assert_eq!(app.session.history.cursor, 99);
    let text = render(&mut app);
    assert!(
        text.contains("SEED-0001") && !text.contains("SEED-0100"),
        "{text}"
    );
    key(&mut app, KeyCode::PageUp);
    assert_eq!(
        app.session.history.cursor,
        99 - gloam_tui::app::HISTORY_ROWS
    );
    key(&mut app, KeyCode::Home);
    assert_eq!(
        (app.session.history.cursor, app.session.history.scroll),
        (0, 0)
    );
}

#[test]
fn the_history_works_with_the_mouse() {
    let mut app = at_history(some_runs());
    render(&mut app);
    click_hit(&mut app, Hit::HistChip(1));
    assert_eq!(app.session.history_runs().len(), 2);
    render(&mut app);
    let (x, y) = center_of(&app, Hit::HistRow(1));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.session.history.cursor, 1);
    mouse(&mut app, MouseEventKind::ScrollDown, x, y);
    assert_eq!(app.session.history.cursor, 1, "clamped to the last run");
    render(&mut app);
    click_hit(&mut app, Hit::LibBack);
    assert_eq!(app.session.screen(), Screen::Title);
}

// ---- event rooms -----------------------------------------------------------

fn at_event(id: gloam_core::event_room::EventId) -> App {
    use gloam_core::event_room::EventRoom;
    use gloam_core::run::Room;
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.room = Some(Room::Event(EventRoom { id, result: None }));
    app
}

#[test]
fn an_event_room_shows_its_story_and_what_each_option_costs() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::KnuckleboneHag);
    assert_eq!(app.session.screen(), Screen::Event);
    let text = render(&mut app);
    for want in [
        "The Knucklebone Hag",
        "rattling bones",
        "Wager gold",
        "Lose 40 gold.",
        "50% chance: Gain 120 gold.",
        "Walk on",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
}

#[test]
fn choosing_an_option_shows_what_happened_and_then_continues_to_the_map() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::PaleTithe);
    key(&mut app, KeyCode::Down); // take the coin
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 99 + 150);
    let text = render(&mut app);
    assert!(text.contains("You gain 150 gold."), "{text}");
    assert!(text.contains("Ache joins your deck."), "{text}");
    assert!(
        text.contains("Continue") && !text.contains("Take the relic"),
        "{text}"
    );
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn an_option_you_cannot_afford_is_refused() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::KnuckleboneHag);
    app.session.run.gold = 10;
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 10);
    assert_eq!(app.session.screen(), Screen::Event, "still choosing");
    assert!(app.session.notice.is_some());
}

#[test]
fn walking_on_leaves_at_once() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::MirrorPool);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn the_shrine_upgrades_a_card_you_choose_after_showing_what_it_becomes() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::WickShrine);
    key(&mut app, KeyCode::Enter); // Light a wick
    assert!(app.session.picking.is_some());
    let text = render(&mut app);
    assert!(text.contains("Choose a card"), "{text}");
    key(&mut app, KeyCode::Enter); // the first card: shows the preview
    assert!(app.session.pick_preview.is_some());
    assert!(!app.session.run.deck[0].upgraded);
    key(&mut app, KeyCode::Enter); // confirm
    assert!(app.session.run.deck[0].upgraded);
    assert_eq!(app.session.run.hp, 70 - 5, "paid only now");
    assert!(app.session.picking.is_none());
    assert!(render(&mut app).contains("is upgraded."));
}

#[test]
fn backing_out_of_the_card_choice_costs_nothing() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::WickShrine);
    key(&mut app, KeyCode::Down); // Snuff a wick: 50 gold
    key(&mut app, KeyCode::Enter);
    assert!(app.session.picking.is_some());
    key(&mut app, KeyCode::Esc);
    assert!(app.session.picking.is_none());
    assert_eq!((app.session.run.gold, app.session.run.deck.len()), (99, 12));
    assert_eq!(app.session.screen(), Screen::Event);
    // And doing it takes the card out for the price.
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter); // marks the card
    assert_eq!((app.session.run.gold, app.session.run.deck.len()), (99, 12));
    key(&mut app, KeyCode::Enter); // confirms
    assert_eq!((app.session.run.gold, app.session.run.deck.len()), (49, 11));
}

#[test]
fn the_pool_transforms_the_card_you_choose() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::MirrorPool);
    let old = app.session.run.deck[0].id;
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_ne!(app.session.run.deck[0].id, old);
    assert_eq!(app.session.run.deck.len(), 12);
}

#[test]
fn following_the_light_starts_an_elite_fight() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::LampInTheReeds);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Combat);
    assert_eq!(
        app.session.combat.as_ref().unwrap().kind,
        gloam_core::rewards::RoomKind::Elite
    );
}

#[test]
fn event_rooms_are_on_the_map_and_in_the_legend() {
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    let start = app.session.run.map.start_nodes()[0];
    app.session.run.map.nodes[start].kind = gloam_core::map::NodeKind::Event;
    let text = render(&mut app);
    assert!(text.contains("Event"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Event);
}

#[test]
fn curses_are_dark_cards_that_cannot_be_played() {
    use gloam_core::card::{CardId, CardRef};
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.deck.push(CardRef::new(CardId::Doubt));
    ch(&mut app, 'd');
    let text = render(&mut app);
    assert!(text.contains("Doubt") && text.contains("Curse"), "{text}");
    assert_eq!(
        gloam_tui::theme::card_border(CardId::Doubt),
        gloam_tui::theme::CURSE_GRAY
    );
}

#[test]
fn an_eternal_card_is_grayed_out_in_a_removal_picker() {
    use gloam_core::card::{CardId, CardRef};
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    app.session.run.deck = vec![CardRef::new(CardId::Brand), CardRef::new(CardId::Cut)];
    app.session.run.room = Some(gloam_core::run::Room::Rest);
    app.session.picking = Some(gloam_middle::session::Pick::ShopRemoval);
    let text = render(&mut app);
    assert!(text.contains("Brand") && text.contains("Eternal"), "{text}");
    key(&mut app, KeyCode::Enter); // the Brand
    assert!(
        app.session.pick_preview.is_none() && app.session.run.deck.len() == 2,
        "refused"
    );
    assert!(app.session.picking.is_some());
}

#[test]
fn the_smith_event_shows_its_two_relics_and_its_brand() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::FacelessSmith);
    let text = render(&mut app);
    for want in [
        "The Faceless Smith",
        "Take the brand",
        "Add Brand to your deck.",
    ] {
        assert!(text.contains(want), "{want} missing\n{text}");
    }
}

#[test]
fn the_exhaust_pile_only_shows_once_a_card_is_exhausted() {
    use gloam_core::card::{Card, CardId};
    let mut app = App::new(seed());
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(!text.contains(gloam_tui::icons::EXHAUST), "{text}");
    let piles = |app: &App| {
        app.hits
            .iter()
            .filter(|h| matches!(h.hit, Hit::Pile(_)))
            .count()
    };
    assert_eq!(piles(&app), 2, "draw and discard");
    let uid = 900;
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .exhaust
        .push(Card {
            uid,
            id: CardId::Siphon,
            upgraded: false,
        });
    let text = render(&mut app);
    assert!(
        text.contains(&format!("{} 1", gloam_tui::icons::EXHAUST)),
        "{text}"
    );
    assert_eq!(piles(&app), 3);
    let a = &app.anchors;
    assert!(a.exhaust_pile.right() < a.discard_pile.x);
    assert_eq!(a.exhaust_pile.y, a.discard_pile.y);
}

#[test]
fn an_exhausted_card_leaves_an_ash_trail_then_lights_the_pile() {
    use gloam_core::{card::CardId, enemy::EnemyKind};
    let mut app = animated_fight(&[EnemyKind::MireLeech]);
    settle(&mut app);
    set_hand(&mut app, &[CardId::Siphon]);
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.combat.as_ref().unwrap().combat.exhaust.len(), 1);

    app.tick(400);
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    terminal.draw(|f| view::draw(&mut app, f)).unwrap();
    let buf = terminal.backend().buffer();
    let ash = theme::mix(theme::STATUS, theme::DIM, (0.5 - 0.10) / (1.0 - 0.10));
    assert!(
        buf.content
            .iter()
            .any(|cell| cell.symbol() == "░" && cell.fg == ash)
    );
    assert!(render(&mut app).contains(&format!("{} 0", gloam_tui::icons::EXHAUST)));

    app.tick(120);
    terminal.draw(|f| view::draw(&mut app, f)).unwrap();
    let pile = app.anchors.exhaust_pile;
    assert_eq!(
        terminal.backend().buffer()[(pile.x, pile.y)].fg,
        theme::STATUS
    );
    assert!(render(&mut app).contains(&format!("{} 1", gloam_tui::icons::EXHAUST)));
    settle(&mut app);
    terminal.draw(|f| view::draw(&mut app, f)).unwrap();
    assert_eq!(
        terminal.backend().buffer()[(pile.x, pile.y)].fg,
        theme::TEXT
    );
}

#[test]
fn an_event_option_shows_what_it_gives_when_looked_at() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::FacelessSmith);
    let text = render(&mut app);
    assert!(
        !text.contains("A random relic"),
        "not before the pause\n{text}"
    );
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Up);
    app.tick(5000);
    let text = render(&mut app);
    // Two relics that aren't picked yet, and the Brand itself with its keywords.
    assert!(text.contains("2 random relics"), "{text}");
    assert!(text.contains("Eternal"), "{text}");
    assert!(text.contains("Brand"), "{text}");
}

#[test]
fn an_event_option_that_works_on_a_card_says_so() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::FogPeddler);
    key(&mut app, KeyCode::Down);
    app.tick(5000);
    let text = render(&mut app);
    assert!(text.contains("Upgrade a card"), "{text}");
    assert!(
        text.contains("Unplayable"),
        "the Haze it adds is explained\n{text}"
    );
}

#[test]
fn gray_event_options_say_what_you_get_when_looked_at() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::TinkersCart);
    let text = render(&mut app);
    assert!(text.contains("Choose 1 of 3 gray cards."), "{text}");
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Up);
    app.tick(5000);
    let text = render(&mut app);
    assert!(text.contains("Choose 1 of 3 gray cards"), "{text}");
    assert!(text.contains("Three different gray cards"), "{text}");

    let mut app = at_event(EventId::Auction);
    key(&mut app, KeyCode::Down);
    app.tick(5000);
    let text = render(&mut app);
    assert!(text.contains("1 random rare gray card"), "{text}");
    assert!(text.contains("One rare gray card"), "{text}");
    key(&mut app, KeyCode::Up);
    app.tick(5000);
    let text = render(&mut app);
    assert!(text.contains("2 random gray cards"), "{text}");
}

#[test]
fn a_gray_choice_from_an_event_opens_the_card_screen_and_can_be_set_aside() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::TinkersCart);
    let deck = app.session.run.deck.len();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.gold, 99 - 60);
    assert_eq!(app.session.screen(), Screen::Rewards);
    key(&mut app, KeyCode::Enter); // opens the picker
    let text = render(&mut app);
    for c in app
        .session
        .run
        .rewards
        .as_ref()
        .unwrap()
        .cards
        .as_ref()
        .unwrap()
    {
        assert!(CardId::GRAY.contains(&c.id));
        assert!(
            text.contains(c.def().name),
            "{} missing\n{text}",
            c.def().name
        );
    }
    key(&mut app, KeyCode::Esc); // back to the screen, then away
    key(&mut app, KeyCode::Esc);
    assert_eq!(
        app.session.screen(),
        Screen::Event,
        "the event's result, not a dead end"
    );
    assert_eq!(app.session.run.deck.len(), deck);
    let text = render(&mut app);
    assert!(
        text.contains("Choose a card") && text.contains("Continue"),
        "{text}"
    );

    // Reopen it and take the first card; the event is still there to leave.
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Rewards);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.deck.len(), deck + 1);
    assert!(CardId::GRAY.contains(&app.session.run.deck.last().unwrap().id));
    assert_eq!(app.session.screen(), Screen::Event);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn leaving_a_gray_choice_unclaimed_forfeits_it_on_the_way_out() {
    use gloam_core::event_room::EventId;
    let mut app = at_event(EventId::LostAndFound);
    key(&mut app, KeyCode::Down); // dig deep
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Rewards);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Event);
    let deck = app.session.run.deck.len();
    key(&mut app, KeyCode::Down); // Continue
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Map);
    assert_eq!(app.session.run.deck.len(), deck);
}

#[test]
fn energy_on_its_way_shows_as_a_status() {
    use gloam_core::status::Status;
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
    let glyph = gloam_tui::icons::status_glyphs(Status::Energized);
    assert!(!render(&mut app).contains(&glyph));
    let p = &mut app.session.combat.as_mut().unwrap().combat.player;
    p.statuses.add(Status::Energized, 2);
    let text = render(&mut app);
    assert!(text.contains(&format!("{glyph} 2")), "{text}");
    assert!(!text.contains("next turn"), "{text}");
}

#[test]
fn the_hand_shows_cut_costs() {
    use gloam_core::combat::CostUntil;
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
    render(&mut app);
    // Not the selected card: that one is drawn a row higher.
    let uid = {
        let ui = app.session.combat.as_mut().unwrap();
        let selected = ui.selected;
        let c = &mut ui.combat;
        let at = (0..c.hand.len())
            .find(|&i| i != selected && c.hand[i].def().cost == 1)
            .expect("a 1-cost card");
        let uid = c.hand[at].uid;
        c.cut_cost(uid, 1, CostUntil::EndOfTurn);
        uid
    };
    let text = render(&mut app);
    let rect = app.anchors.hand.iter().find(|(u, _)| *u == uid).unwrap().1;
    let top: String = text
        .lines()
        .nth(rect.y as usize)
        .unwrap()
        .chars()
        .skip(rect.x as usize)
        .take(rect.width as usize)
        .collect();
    assert!(top.contains("▐ 0 ▌"), "{top}");
}

#[test]
fn the_piles_show_cut_costs() {
    use gloam_core::combat::CostUntil;
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::MireLeech]);
    render(&mut app);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        let at = c
            .hand
            .iter()
            .position(|x| x.def().cost == 1)
            .expect("a 1-cost card");
        let card = c.hand.remove(at);
        c.hand.clear();
        c.discard.clear();
        c.discard.push(card);
        c.cut_cost(card.uid, 1, CostUntil::EndOfCombat);
    }
    ch(&mut app, 'p');
    ch(&mut app, '2');
    let text = render(&mut app);
    assert!(text.contains("▐ 0 ▌"), "{text}");
    assert!(!text.contains("▐ 1 ▌"), "{text}");
}

#[test]
fn start_run_opens_a_dialog_to_choose_a_character() {
    use gloam_core::character::Character;
    use gloam_core::relic::RelicId;
    let mut app = menu_app();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(0));
    assert_eq!(app.session.screen(), Screen::NewRun);
    let text = render(&mut app);
    for needle in [
        "The Haunter",
        "The Keeper",
        "The Witch",
        "Starting deck (12 cards)",
        "Pale Wick",
        "3 a turn",
    ] {
        assert!(text.contains(needle), "{needle}\n{text}");
    }
    // Pick the Keeper by clicking his portrait, then begin.
    click_hit(&mut app, Hit::CharPick(1));
    assert_eq!(app.session.menu.character, Character::Keeper);
    let text = render(&mut app);
    for needle in ["Keeper's Lantern", "2 a turn", "5× Singe", "Kindling"] {
        assert!(text.contains(needle), "{needle}\n{text}");
    }
    click_hit(&mut app, Hit::CharBegin);
    assert_eq!(app.session.run.character, Character::Keeper);
    assert_eq!(app.session.run.relics, vec![RelicId::KeepersLantern]);
    assert_eq!(app.session.run.deck.len(), 12);
}

#[test]
fn mush_has_no_explanation_under_him_but_a_hover() {
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    click_hit(&mut app, Hit::CharPick(2));
    click_hit(&mut app, Hit::CharBegin);
    into_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("Mush 5/5"), "{text}");
    assert!(!text.contains("Takes hits"), "{text}");
    hover(&mut app, Hit::Mush);
    app.tick(1000);
    let text = render(&mut app).replace("  ", " ");
    assert!(text.contains("mushroom ally"), "{text}");
    assert!(text.contains("HP 5/5"), "{text}");
}

#[test]
fn witch_can_grow_mush_and_charge_his_attack_with_spore_from_the_picker() {
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    click_hit(&mut app, Hit::CharPick(2));
    let text = render(&mut app);
    assert!(text.contains("Tin Terrarium") && text.contains("4× Stem") && text.contains("64"));
    click_hit(&mut app, Hit::CharBegin);
    assert_eq!(app.session.run.character, Character::Witch);
    into_fight(&mut app);
    assert!(render(&mut app).contains("Mush 5/5"));
    set_hand(
        &mut app,
        &[CardId::SeedBed, CardId::SporeShot, CardId::GillVolley],
    );

    hover_card(&mut app, 0);
    app.tick(700);
    let text = render(&mut app);
    assert!(text.contains("Grow") && text.contains("max HP"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert!(render(&mut app).contains("Mush 8/8"));

    ch(&mut app, '1');
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_mut().unwrap();
    assert_eq!(
        ui.combat.enemies[0]
            .statuses
            .get(gloam_core::status::Status::Spore),
        2
    );
    ui.play(0);
    assert_eq!(ui.target_preview(0), Some((12, 10, 1)));
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(
        ui.combat.enemies[0]
            .statuses
            .get(gloam_core::status::Status::Spore),
        1
    );
    assert!(ui.log.iter().any(|line| line.contains("Mush strikes")));
}

#[test]
fn deep_roots_shows_as_a_status_with_its_uses_until_it_saves_mush() {
    use gloam_core::status::Status;
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    click_hit(&mut app, Hit::CharPick(2));
    render(&mut app);
    click_hit(&mut app, Hit::CharBegin);
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::DeepRoots]);
    app.session.combat.as_mut().unwrap().combat.hand[0].upgraded = true;
    key(&mut app, KeyCode::Enter);
    settle(&mut app);
    let glyph = gloam_tui::icons::status_glyphs(Status::DeepRoots);
    let text = render(&mut app);
    assert!(text.contains(&glyph), "the status icon shows\n{text}");
    hover(&mut app, Hit::Player);
    app.tick(700);
    let text = render(&mut app);
    assert!(
        text.contains("Deep Roots 2") && text.contains("Uses left: 2"),
        "{text}"
    );
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .enemies
        .truncate(1);
    for left in [1, 0] {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.enemies[0].intent = gloam_core::enemy::mire_leech::BITE;
        ch(&mut app, 'e');
        settle(&mut app);
        let c = &app.session.combat.as_ref().unwrap().combat;
        assert_eq!(c.player.statuses.get(Status::DeepRoots), left);
        assert!(c.mush().is_some(), "he was saved, not killed");
        if left == 1 {
            let text = render(&mut app);
            assert!(text.contains(&glyph), "one use is still shown\n{text}");
        }
    }
    hover(&mut app, Hit::Player);
    app.tick(700);
    let text = render(&mut app);
    assert!(!text.contains(&glyph), "and it is gone once spent\n{text}");
    assert!(text.contains("No buffs or debuffs"), "{text}");
}

#[test]
fn the_start_run_dialog_works_from_the_keyboard() {
    use gloam_core::character::Character;
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.mode, Mode::NewRun);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.session.menu.character, Character::Keeper);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.session.menu.character, Character::Witch);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.session.menu.character, Character::Haunter);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.session.menu.character, Character::Witch);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.session.menu.character, Character::Keeper);
    // The seed can be edited here; Esc then backs out, and the choice stays.
    ch(&mut app, 'e');
    type_text(&mut app, "7qmx2pak");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.menu.seed.to_string(), "7QMX-2PAK");
    assert_eq!(app.session.mode, Mode::NewRun);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.mode, Mode::Menu);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.menu.character, Character::Keeper);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.mode, Mode::Run);
    assert_eq!(app.session.run.character, Character::Keeper);
    assert_eq!(app.session.run.seed.to_string(), "7QMX-2PAK");
}

#[test]
fn the_keepers_cards_have_his_color() {
    use gloam_core::card::CardId;
    assert_eq!(theme::card_border(CardId::Singe), theme::KEEPER);
    assert_eq!(theme::card_border(CardId::Cut), theme::CHARACTER);
    assert_ne!(theme::KEEPER, theme::CHARACTER);
}

#[test]
fn every_ancient_fills_the_screen_with_a_picture_and_lays_the_offers_over_it() {
    use gloam_core::ancient::Ancient;
    for who in Ancient::ALL {
        let mut app = App::new(seed());
        app.session.run.ancient = who;
        let text = render(&mut app);
        let lines: Vec<&str> = text.lines().collect();
        // The picture is most of the height and a good part of the width.
        let art_rows = lines.iter().filter(|l| l.contains('█')).count();
        assert!(
            art_rows >= 20,
            "{who:?}: {art_rows} rows of picture\n{text}"
        );
        assert!(
            text.contains(who.name()) && text.contains(who.greeting(app.session.run.character)),
            "{text}"
        );
        // The offers sit over its bottom: every offer's name is under some picture.
        let first_tile = lines.iter().position(|l| l.contains(" Gift ")).unwrap();
        assert!(
            first_tile >= 30,
            "{who:?}: offers start at row {first_tile}"
        );
        assert!(
            lines[..first_tile]
                .iter()
                .rev()
                .take(3)
                .any(|l| l.chars().any(|c| matches!(c, '█' | '▓' | '▒' | '░'))),
            "{who:?}: the picture runs down to the offers"
        );
    }
}

#[test]
fn clicking_an_offer_on_the_ancients_screen_takes_it() {
    let mut app = App::new(seed());
    render(&mut app);
    let gold = app.session.run.gold;
    let first = app.session.entries()[0].detail.clone();
    click_hit(&mut app, Hit::Choice(0));
    assert!(app.session.run.offers.is_empty(), "{first}");
    assert_ne!(app.session.screen(), Screen::Ancient);
    let _ = gold;
}

#[test]
fn the_ancients_speak_differently_to_each_character() {
    use gloam_core::ancient::Ancient;
    use gloam_core::character::Character;
    for who in Ancient::ALL {
        let mut said = Vec::new();
        for ch in Character::ALL {
            let mut app = App::new(seed());
            app.session.run = gloam_core::run::Run::with_character(seed(), ch);
            app.session.run.ancient = who;
            let text = render(&mut app);
            assert!(text.contains(who.greeting(ch)), "{who:?} to {ch:?}\n{text}");
            assert!(text.contains(who.prompt(ch)), "{who:?} to {ch:?}\n{text}");
            said.push(who.prompt(ch));
        }
        assert_ne!(said[0], said[1], "{who:?} says the same to everyone");
    }
}

#[test]
fn the_ancient_plants_their_staff_before_the_offer_is_taken() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    assert_eq!(app.session.screen(), Screen::Ancient);
    assert!(app.animating(), "the ancient is always moving a little");
    render(&mut app);
    key(&mut app, KeyCode::Enter);
    // Not yet: the staff comes down first.
    assert_eq!(app.session.screen(), Screen::Ancient);
    assert!(!app.session.run.offers.is_empty());
    app.tick(200);
    let during = render(&mut app);
    assert_eq!(app.session.screen(), Screen::Ancient, "{during}");
    app.tick(view::PLANT_MS);
    assert_ne!(app.session.screen(), Screen::Ancient);
    assert!(app.session.run.offers.is_empty());
}

#[test]
fn any_key_cuts_the_staff_short_and_only_does_that() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Ancient);
    key(&mut app, KeyCode::Char(' '));
    assert!(
        app.session.run.offers.is_empty(),
        "the offer was taken at once"
    );
    assert!(app.flourish.is_none());
}

#[test]
fn with_animations_off_the_offer_is_taken_at_once_and_the_picture_is_still() {
    let mut app = App::new(seed());
    let a = render(&mut app);
    app.tick(1700);
    let b = render(&mut app);
    assert_eq!(a, b, "nothing moves when animations are off");
    assert!(!app.animating());
    key(&mut app, KeyCode::Enter);
    assert_ne!(app.session.screen(), Screen::Ancient);
}

#[test]
fn the_ancient_screen_changes_as_time_passes_when_animations_are_on() {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    let a = render(&mut app);
    app.tick(500);
    let b = render(&mut app);
    assert_ne!(a, b, "the weather should drift");
}

/// A main menu that has a run to continue.
fn menu_with_saved_run() -> App {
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
fn starting_a_new_run_over_a_saved_one_asks_first() {
    let mut app = menu_with_saved_run();
    key(&mut app, KeyCode::Down); // Start new run
    key(&mut app, KeyCode::Enter);
    assert!(app.session.confirm_new);
    assert_eq!(app.session.mode, Mode::Menu, "nothing happens yet");
    let text = render(&mut app);
    assert!(text.contains("Are you sure"), "{text}");
    assert!(text.contains("will be lost"), "{text}");
    assert_eq!(app.confirm_sel, ConfirmSel::No, "starts on the safe answer");
    // Enter on the default, Esc and n all keep the run.
    for cancel in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('n')] {
        key(&mut app, cancel);
        assert!(
            !app.session.confirm_new
                && app.session.mode == Mode::Menu
                && app.session.resume.is_some()
        );
        key(&mut app, KeyCode::Enter);
        assert!(app.session.confirm_new, "{cancel:?}");
    }
    // Other keys do nothing while asking, not even quit.
    ch(&mut app, 'x');
    key(&mut app, KeyCode::Down);
    assert!(app.session.confirm_new && !app.session.quit);
    ch(&mut app, 'y');
    assert!(!app.session.confirm_new);
    assert_eq!(app.session.mode, Mode::NewRun);
    assert!(
        app.session.resume.is_some(),
        "the save is only replaced when the run begins"
    );
}

#[test]
fn the_new_run_question_can_be_answered_with_the_arrows_or_the_mouse() {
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
    assert!(app.session.confirm_new);
    render(&mut app);
    click_hit(&mut app, Hit::ConfirmNo);
    assert!(!app.session.confirm_new && app.session.mode == Mode::Menu);
    click_hit(&mut app, Hit::Choice(1));
    render(&mut app);
    // Clicking away is a no.
    click(&mut app, 2, 2);
    assert!(!app.session.confirm_new && app.session.mode == Mode::Menu);
    click_hit(&mut app, Hit::Choice(1));
    render(&mut app);
    click_hit(&mut app, Hit::ConfirmYes);
    assert_eq!(app.session.mode, Mode::NewRun);
}

#[test]
fn continuing_and_a_first_run_ask_nothing() {
    let mut app = menu_with_saved_run();
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Combat);
    let mut app = menu_app();
    key(&mut app, KeyCode::Enter);
    assert!(!app.session.confirm_new);
    assert_eq!(app.session.mode, Mode::NewRun);
}

#[test]
fn settings_open_from_the_menu_with_the_mouse() {
    let mut app = menu_app();
    render(&mut app);
    click_hit(&mut app, Hit::Choice(4));
    assert!(app.options.is_some());
    render(&mut app);
    click_hit(&mut app, Hit::OptRow(0));
    assert_eq!(app.anim.speed(), AnimSpeed::Fast);
    // Only the four settings are rows.
    assert_eq!(app.option_rows(), 4);
    click(&mut app, 2, 2);
    assert!(app.options.is_none());
}

#[test]
fn every_enemy_is_drawn_in_several_colours_with_glowing_eyes() {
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
fn enemies_differ_from_each_other_in_colour() {
    use gloam_core::enemy::EnemyKind;
    use gloam_tui::widgets::enemy_palette;
    let looks: std::collections::HashSet<String> = EnemyKind::ALL
        .iter()
        .map(|k| format!("{:?}", enemy_palette(*k).outline))
        .collect();
    assert!(looks.len() >= EnemyKind::ALL.len() - 1, "{looks:?}");
}

#[test]
fn the_relic_list_filters_by_rarity_and_ancient() {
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
fn a_box_can_also_keep_things_out() {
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
fn the_filter_column_works_with_the_mouse() {
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    let all = app.library_len();
    render(&mut app);
    // The sixth item is the first Type box (five sort buttons come first).
    let (x, y) = center_of(&app, Hit::LibFilter(5));
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), x, y);
    assert_eq!(app.session.library.focus, gloam_tui::app::LibFocus::Filters);
    assert!(app.library_len() < all, "the box was ticked");
    let text = render(&mut app);
    assert!(text.contains("[✓]"), "{text}");
    // Clicking a card hands the keys back to the list.
    let (cx, cy) = center_of(&app, Hit::LibItem(0));
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), cx, cy);
    assert_eq!(app.session.library.focus, gloam_tui::app::LibFocus::List);
    // Pointing at a box lights it but does not take the keys from the list.
    render(&mut app);
    let (fx, fy) = center_of(&app, Hit::LibFilter(2));
    mouse(&mut app, MouseEventKind::Moved, fx, fy);
    assert_eq!(app.session.library.focus, gloam_tui::app::LibFocus::List);
    assert_eq!(app.session.library.filter_cursor, 2);
}

#[test]
fn the_keys_move_between_the_list_and_the_filter_column() {
    use gloam_tui::app::LibFocus;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    // Left from the first card goes to the filters; right comes back.
    key(&mut app, KeyCode::Left);
    assert_eq!(app.session.library.focus, LibFocus::Filters);
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    assert_eq!(app.session.library.filter_cursor, 2);
    key(&mut app, KeyCode::Right);
    assert_eq!(app.session.library.focus, LibFocus::List);
    // From a card further in, left moves along the row.
    key(&mut app, KeyCode::Right);
    key(&mut app, KeyCode::Left);
    assert_eq!(app.session.library.focus, LibFocus::List);
    ch(&mut app, 'f');
    assert_eq!(app.session.library.focus, LibFocus::Filters);
    ch(&mut app, 'f');
    assert_eq!(app.session.library.focus, LibFocus::List);
    // The ancients have no column.
    ch(&mut app, '4');
    ch(&mut app, 'f');
    assert_eq!(app.session.library.focus, LibFocus::List);
    assert!(!render(&mut app).contains("Filters"));
}

#[test]
fn the_enemy_list_filters_by_place_and_tier_and_says_where_they_live() {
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
fn every_screen_shows_the_version_and_commit() {
    let label = gloam_tui::version_label();
    assert!(label.starts_with("v") && label.contains(' '), "{label}");
    let mut app = App::main_menu(seed());
    assert!(render(&mut app).contains(&label), "title");
    let mut app = fight_against(&[gloam_core::enemy::EnemyKind::GutterRat]);
    assert!(render(&mut app).contains(&label), "combat");
}

#[test]
fn a_chest_opens_straight_onto_its_relic() {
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
fn c_opens_the_combat_log_and_it_scrolls() {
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
    assert_eq!(app.session.viewer.open, Some(gloam_tui::app::Overlay::Log));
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
    assert_eq!(app.session.viewer.scroll, 10);
    key(&mut app, KeyCode::Up);
    assert_eq!(app.session.viewer.scroll, 11);
    mouse(&mut app, MouseEventKind::ScrollUp, 40, 20);
    assert_eq!(app.session.viewer.scroll, 14);
    mouse(&mut app, MouseEventKind::ScrollDown, 40, 20);
    assert_eq!(app.session.viewer.scroll, 11);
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
        app.session.viewer.scroll < 120,
        "clamped to the oldest line"
    );
    key(&mut app, KeyCode::End);
    assert_eq!(app.session.viewer.scroll, 0);

    // Esc closes it, and it starts at the newest line again.
    key(&mut app, KeyCode::PageUp);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.viewer.open, None);
    ch(&mut app, 'c');
    assert_eq!(app.session.viewer.scroll, 0);
    ch(&mut app, 'c');
    assert_eq!(app.session.viewer.open, None, "c closes it too");
}

#[test]
fn clicking_the_log_opens_it() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    render(&mut app);
    click_hit(&mut app, Hit::Log);
    assert_eq!(app.session.viewer.open, Some(gloam_tui::app::Overlay::Log));
}

#[test]
fn the_incense_tab_lists_every_incense_and_filters_them() {
    use gloam_core::incense::IncenseId;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '6');
    assert_eq!(app.session.library.tab, LibTab::Incense);
    assert_eq!(app.library_len(), IncenseId::ALL.len());
    for (i, id) in IncenseId::ALL.into_iter().enumerate() {
        app.session.library.cursor = i;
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
    app.session.library.cursor = 3;
    let all = app.library_len();
    press_filter(&mut app, 0, 4);
    let thrown = app.library_len();
    assert!(thrown > 0 && thrown < all);
    assert_eq!(app.session.library.cursor, 0);
    assert!(app.library_incense().iter().all(|i| i.verb() == "Throw"));
    ch(&mut app, 'c');
    assert_eq!(app.library_len(), all);
}

#[test]
fn the_effects_tab_explains_every_status_and_card_word() {
    use gloam_middle::library::EffectItem;
    let mut app = App::main_menu(seed());
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Library);
    ch(&mut app, '7');
    assert_eq!(app.session.library.tab, LibTab::Effects);
    let all = EffectItem::all();
    assert_eq!(app.library_len(), all.len());
    for (i, e) in all.iter().enumerate() {
        app.session.library.cursor = i;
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
    app.session.library.cursor = 5;
    press_filter(&mut app, 0, 1);
    assert_eq!(app.session.library.cursor, 0);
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
fn every_filter_label_fits_in_the_filter_column() {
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

// ---- quick play -----------------------------------------------------------

use gloam_core::card::CardRef;
use gloam_core::quick_shop::{Offer, OfferKind, QuickShop};
use gloam_core::run::{Room, RunMode};
use gloam_middle::command::Command;
use gloam_middle::session::Pick;

/// Choose the entry with `choice` from the current list.
fn choose(app: &mut App, choice: Command) {
    let at = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == choice)
        .unwrap_or_else(|| panic!("no entry for {choice:?}"));
    app.cursor = at;
    key(app, KeyCode::Enter);
}

/// A Quick Play run started from the title, past the ancient, on the card pool.
fn quick_app() -> App {
    let mut app = App::main_menu(seed());
    choose(&mut app, Command::QuickPlay);
    assert_eq!(app.session.mode, Mode::NewRun);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.screen(), Screen::Ancient);
    key(&mut app, KeyCode::Enter); // first boon
    app.tick(view::PLANT_MS);
    app
}

fn offer(kind: OfferKind, card: CardRef) -> Offer {
    Offer {
        kind,
        taken: false,
        relic: None,
        incense: None,
        cards: if kind == OfferKind::TwoCards {
            vec![card, card]
        } else {
            Vec::new()
        },
    }
}

#[test]
fn quick_play_starts_from_the_title() {
    let mut app = App::main_menu(seed());
    let text = render(&mut app);
    assert!(text.contains("Quick Play"), "{text}");
    choose(&mut app, Command::QuickPlay);
    assert_eq!(app.session.mode, Mode::NewRun);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.mode, RunMode::Quick);
    assert_eq!(app.session.run.seed, seed());
    assert_eq!(app.session.screen(), Screen::Ancient);
    // The plain start still plays a normal run.
    let mut normal = App::main_menu(seed());
    choose(&mut normal, Command::StartRun);
    key(&mut normal, KeyCode::Enter);
    assert_eq!(normal.session.run.mode, RunMode::Normal);
}

#[test]
fn the_pool_toggles_up_to_three_and_confirms() {
    let mut app = quick_app();
    assert_eq!(app.session.screen(), Screen::QuickPool);
    let entries = app.session.entries();
    assert_eq!(entries.len(), 21, "20 cards and Confirm");
    assert_eq!(entries[20].choice, Command::PoolConfirm);
    let pool = app.session.run.quick_pool.clone();
    let text = render(&mut app);
    assert!(text.contains("Take up to 3 (0 selected)"), "{text}");
    for i in 0..3 {
        choose(&mut app, Command::PoolToggle(i));
    }
    assert_eq!(app.session.quick_selected, vec![0, 1, 2]);
    assert!(render(&mut app).contains("Take up to 3 (3 selected)"));
    // A fourth does nothing, and a second press deselects.
    choose(&mut app, Command::PoolToggle(3));
    assert_eq!(app.session.quick_selected, vec![0, 1, 2]);
    choose(&mut app, Command::PoolToggle(0));
    assert_eq!(app.session.quick_selected, vec![1, 2]);
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::PoolConfirm);
    assert_eq!(app.session.run.deck.len(), deck + 2);
    assert_eq!(app.session.run.deck[deck].id, pool[1]);
    assert_eq!(app.session.run.deck[deck + 1].id, pool[2]);
    assert!(app.session.quick_selected.is_empty());
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn the_pool_draws_20_cards_in_a_grid_at_150x40() {
    let mut app = quick_app();
    assert_eq!(app.session.screen(), Screen::QuickPool);
    let text = render_at(&mut app, 150, 40);
    for id in app.session.run.quick_pool.clone() {
        let name = CardRef::from(id).def().display_name();
        assert!(text.contains(&name), "missing {name}\n{text}");
    }
    assert!(text.contains("Confirm"), "{text}");
    for i in 0..20 {
        center_of(&app, Hit::PoolCard(i));
    }
    center_of(&app, Hit::PoolConfirm);
    // No two cards overlap, and all stay on the screen.
    let rects: Vec<_> = (0..20)
        .map(|i| {
            let (x, y) = center_of(&app, Hit::PoolCard(i));
            assert!(x < 150 && y < 40);
            (x, y)
        })
        .collect();
    let mut seen = rects.clone();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 20);
}

#[test]
fn clicking_a_pool_card_selects_it_and_again_deselects() {
    let mut app = quick_app();
    render(&mut app);
    click_hit(&mut app, Hit::PoolCard(4));
    assert_eq!(app.session.quick_selected, vec![4]);
    assert!(render(&mut app).contains("Take up to 3 (1 selected)"));
    click_hit(&mut app, Hit::PoolCard(4));
    assert!(app.session.quick_selected.is_empty());
}

#[test]
fn a_fourth_click_does_nothing_and_confirm_takes_the_selected_cards() {
    let mut app = quick_app();
    let pool = app.session.run.quick_pool.clone();
    let deck = app.session.run.deck.len();
    render(&mut app);
    for i in [2, 7, 11, 15] {
        click_hit(&mut app, Hit::PoolCard(i));
    }
    assert_eq!(app.session.quick_selected, vec![2, 7, 11]);
    render(&mut app);
    click_hit(&mut app, Hit::PoolConfirm);
    assert_eq!(app.session.run.deck.len(), deck + 3);
    assert_eq!(app.session.run.deck[deck].id, pool[2]);
    assert_eq!(app.session.run.deck[deck + 2].id, pool[11]);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn the_pool_grid_moves_by_card_and_row_with_the_arrows() {
    let mut app = quick_app();
    app.cursor = 0;
    key(&mut app, KeyCode::Right);
    assert_eq!(app.cursor, 1);
    key(&mut app, KeyCode::Down);
    assert_eq!(app.cursor, 6);
    key(&mut app, KeyCode::Left);
    key(&mut app, KeyCode::Up);
    assert_eq!(app.cursor, 0);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.quick_selected, vec![0]);
}

#[test]
fn the_pool_confirms_with_nothing_taken() {
    let mut app = quick_app();
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::PoolConfirm);
    assert_eq!(app.session.run.deck.len(), deck);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn the_quick_shop_shows_its_offers_and_takes_three() {
    let mut app = quick_app();
    choose(&mut app, Command::PoolConfirm);
    let card = app.session.run.deck[0];
    let kinds = [
        OfferKind::Heal,
        OfferKind::Vitality,
        OfferKind::RandomUpgrade,
        OfferKind::PickUpgrade,
        OfferKind::Removal,
        OfferKind::TwoCards,
    ];
    app.session.run.room = Some(Room::QuickShop(QuickShop {
        offers: kinds.iter().map(|k| offer(*k, card)).collect(),
        taken: 0,
    }));
    assert_eq!(app.session.screen(), Screen::QuickShop);
    let entries = app.session.entries();
    assert_eq!(entries.len(), 7, "six offers and Leave");
    assert_eq!(entries[6].choice, Command::Leave);
    let text = render(&mut app);
    for k in kinds {
        assert!(text.contains(k.name()), "{} missing\n{text}", k.name());
    }

    let max = app.session.run.max_hp;
    choose(&mut app, Command::TakeOffer(1)); // Vitality
    assert_eq!(app.session.run.max_hp, max + 8);
    assert!(render(&mut app).contains("TAKEN"));
    // Taking it again is refused.
    choose(&mut app, Command::TakeOffer(1));
    assert_eq!(app.session.run.max_hp, max + 8);

    // Removal asks for a card of the deck, and Back spends nothing.
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::TakeOffer(4));
    assert_eq!(app.session.picking, Some(Pick::QuickOffer(4)));
    assert_eq!(
        app.session.pick_kind(),
        Some(gloam_core::event_room::PickKind::Remove)
    );
    choose(&mut app, Command::BackFromPick);
    assert!(app.session.picking.is_none());
    assert_eq!(app.session.run.deck.len(), deck);
    choose(&mut app, Command::TakeOffer(4));
    choose(&mut app, Command::Pick(0));
    assert_eq!(app.session.run.deck.len(), deck, "only marked so far");
    choose(&mut app, Command::Pick(0));
    assert_eq!(app.session.run.deck.len(), deck - 1);
    assert_eq!(app.session.screen(), Screen::QuickShop);

    choose(&mut app, Command::TakeOffer(0)); // Heal: the third
    assert_eq!(app.session.run.hp, app.session.run.max_hp);
    // A fourth is refused, with a word about it.
    app.session.notice = None;
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::TakeOffer(5));
    assert!(app.session.notice.is_some());
    assert_eq!(app.session.run.deck.len(), deck);

    // Leaving still works after the third pick.
    choose(&mut app, Command::Leave);
    assert_eq!(app.session.screen(), Screen::Map);
}

#[test]
fn the_rare_card_offer_opens_the_rewards_and_comes_back_to_the_shop() {
    let mut app = quick_app();
    choose(&mut app, Command::PoolConfirm);
    let card = app.session.run.deck[0];
    app.session.run.room = Some(Room::QuickShop(QuickShop {
        offers: vec![offer(OfferKind::RareCards, card)],
        taken: 0,
    }));
    if let Some(Room::QuickShop(shop)) = &mut app.session.run.room {
        shop.offers[0].cards = vec![card];
    }
    choose(&mut app, Command::TakeOffer(0));
    assert_eq!(app.session.screen(), Screen::Rewards);
    choose(&mut app, Command::RewardCards);
    choose(&mut app, Command::RewardCard(0));
    assert_eq!(app.session.screen(), Screen::QuickShop);
}

#[test]
fn the_quick_map_has_eight_nodes_and_fits_150x40() {
    let mut app = quick_app();
    choose(&mut app, Command::PoolConfirm);
    assert_eq!(app.session.screen(), Screen::Map);
    let text = render_at(&mut app, 150, 40);
    assert!(text.contains("Floor 0/7"), "{text}");
    let map = &app.session.run.map;
    assert_eq!(map.nodes.len(), 8);
    for node in &map.nodes {
        if node.kind == gloam_core::map::NodeKind::Boss {
            continue;
        }
        let token = view::map::token(node.kind, false);
        assert!(text.contains(&token), "{token} missing\n{text}");
    }
    let nodes = app
        .hits
        .iter()
        .filter(|h| matches!(h.hit, Hit::MapNode(_)))
        .count();
    assert_eq!(nodes, 8, "every node is on screen\n{text}");
}

#[test]
fn a_quick_run_resumes_from_a_save_mid_pool() {
    use gloam_middle::session::SaveOp;
    let mut a = quick_app();
    choose(&mut a, Command::PoolToggle(4));
    let pool = a.session.run.quick_pool.clone();
    let saved = match a.session.take_pending_save() {
        Some(SaveOp::Write(s)) => *s,
        other => panic!("{other:?}"),
    };
    let saved: gloam_middle::save::SavedRun =
        serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
    let mut b = App::main_menu(Seed::from_bits(99));
    b.session.resume = Some(saved);
    choose(&mut b, Command::Continue);
    assert_eq!(b.session.run.mode, RunMode::Quick);
    assert_eq!(b.session.screen(), Screen::QuickPool);
    assert_eq!(b.session.run.quick_pool, pool);
    assert!(b.session.quick_selected.is_empty());
    choose(&mut b, Command::PoolConfirm);
    assert_eq!(b.session.screen(), Screen::Map);
}

// ---- quick play: the final fixes -------------------------------------------

/// The line of the top bar (it names the floor).
fn top_bar(text: &str) -> String {
    text.lines()
        .find(|l| l.contains("Floor"))
        .unwrap_or_else(|| {
            panic!(
                "no top bar
{text}"
            )
        })
        .to_string()
}

#[test]
fn quick_play_hides_gold_from_the_status_bar_and_normal_keeps_it() {
    let mut quick = quick_app();
    choose(&mut quick, Command::PoolConfirm);
    assert_eq!(quick.session.screen(), Screen::Map);
    let bar = top_bar(&render(&mut quick));
    assert!(!bar.to_lowercase().contains("gold"), "{bar}");
    assert!(bar.contains("HP"), "{bar}");
    let mut normal = App::new(seed());
    normal.session.run.offers.clear();
    let bar = top_bar(&render(&mut normal));
    assert!(bar.contains("Gold"), "{bar}");
}

#[test]
fn quick_play_spoils_show_no_gold() {
    let mut quick = quick_app();
    choose(&mut quick, Command::PoolConfirm);
    let card = quick.session.run.deck[0].id;
    quick.session.run.rewards = Some(gloam_core::rewards::Rewards {
        gold: None,
        cards: Some(vec![CardRef::from(card)]),
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    quick.session.rewards_open = true;
    assert_eq!(quick.session.screen(), Screen::Rewards);
    let text = render(&mut quick);
    assert!(!text.to_lowercase().contains("gold"), "{text}");
}

#[test]
fn a_quick_win_says_three_bosses_like_a_normal_one() {
    let mut normal = won_run();
    let text = render(&mut normal);
    assert!(text.contains("3 bosses have fallen"), "{text}");
    assert!(text.contains("3 bosses beaten"), "{text}");
    let mut quick = won_run();
    quick.session.run.mode = RunMode::Quick;
    let text = render(&mut quick);
    assert!(text.contains("3 bosses have fallen"), "{text}");
    assert!(text.contains("3 bosses beaten"), "{text}");
}

/// A Quick run on the map with a free shop of these offers.
fn quick_shop_app(kinds: &[OfferKind]) -> App {
    let mut app = quick_app();
    choose(&mut app, Command::PoolConfirm);
    let card = app.session.run.deck[0];
    app.session.run.room = Some(Room::QuickShop(QuickShop {
        offers: kinds
            .iter()
            .map(|k| {
                let mut o = offer(*k, card);
                if *k == OfferKind::RareCards {
                    o.cards = vec![card];
                }
                o
            })
            .collect(),
        taken: 0,
    }));
    app
}

#[test]
fn a_rare_choice_left_unclaimed_is_spent_and_does_not_come_back() {
    let mut app = quick_shop_app(&[OfferKind::RareCards, OfferKind::Heal, OfferKind::Vitality]);
    choose(&mut app, Command::TakeOffer(0));
    assert_eq!(app.session.screen(), Screen::Rewards);
    choose(&mut app, Command::Proceed);
    assert_eq!(app.session.screen(), Screen::QuickShop);
    assert!(app.session.run.rewards.is_none(), "the offer is spent");
    // Another offer does not bring it back.
    choose(&mut app, Command::TakeOffer(1));
    assert_eq!(app.session.screen(), Screen::QuickShop);
    assert!(!app.session.rewards_open && app.session.run.rewards.is_none());
    // Nor does Esc on the spoils leave it behind.
    let mut app = quick_shop_app(&[OfferKind::RareCards, OfferKind::Heal]);
    choose(&mut app, Command::TakeOffer(0));
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::QuickShop);
    assert!(app.session.run.rewards.is_none());
    choose(&mut app, Command::TakeOffer(1));
    assert_eq!(app.session.screen(), Screen::QuickShop);
}

#[test]
fn the_rare_choice_as_the_third_offer_opens_and_closes_cleanly() {
    let mut app = quick_shop_app(&[OfferKind::Heal, OfferKind::Vitality, OfferKind::RareCards]);
    choose(&mut app, Command::TakeOffer(0));
    choose(&mut app, Command::TakeOffer(1));
    assert_eq!(app.session.screen(), Screen::QuickShop);
    choose(&mut app, Command::TakeOffer(2));
    assert_eq!(
        app.session.screen(),
        Screen::Rewards,
        "the third pick opens it"
    );
    let deck = app.session.run.deck.len();
    choose(&mut app, Command::RewardCards);
    choose(&mut app, Command::RewardCard(0));
    assert_eq!(app.session.run.deck.len(), deck + 1);
    assert_eq!(app.session.screen(), Screen::QuickShop);
    assert!(app.session.run.rewards.is_none() && !app.session.rewards_open);
}

#[test]
fn taking_another_offer_never_opens_stray_rewards() {
    let mut app = quick_shop_app(&[OfferKind::Heal, OfferKind::Vitality]);
    let card = app.session.run.deck[0].id;
    // Something left over in the rewards that is not the rare choice just taken.
    app.session.run.rewards = Some(gloam_core::rewards::Rewards {
        gold: None,
        cards: Some(vec![CardRef::from(card)]),
        extra_cards: None,
        then_cards: None,
        relic: None,
        incense: None,
    });
    app.session.rewards_open = false;
    choose(&mut app, Command::TakeOffer(0));
    assert_eq!(app.session.screen(), Screen::QuickShop);
}

#[test]
fn a_full_shop_shows_the_rest_as_unavailable_with_a_reason() {
    let mut app = quick_shop_app(&[
        OfferKind::Heal,
        OfferKind::Vitality,
        OfferKind::RandomUpgrade,
        OfferKind::TwoCards,
    ]);
    for i in 0..2 {
        choose(&mut app, Command::TakeOffer(i));
    }
    assert!(app.session.entries()[3].enabled, "two taken: still open");
    choose(&mut app, Command::TakeOffer(2));
    let entries = app.session.entries();
    assert!(!entries[3].enabled);
    assert!(entries[3].why_not.is_some());
    assert!(entries.last().unwrap().enabled, "Leave stays");
    let text = render(&mut app);
    assert!(text.contains("3 offers"), "{text}");
}

#[test]
fn etching_needle_makes_the_hand_selectable_and_esc_does_nothing() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::EtchingNeedle, CardId::Cut, CardId::Cut]);
    app.session.combat.as_mut().unwrap().combat.player.energy = 3;
    app.session.combat.as_mut().unwrap().select(0);
    key(&mut app, KeyCode::Enter);
    assert!(matches!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingCard { .. }
    ));
    let text = render(&mut app);
    assert!(
        text.contains("Choose a card: it costs 1 less this fight"),
        "{text}"
    );
    // Nothing else acts, and Esc does nothing.
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'e');
    assert!(matches!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingCard { .. }
    ));
    // The hand is selectable: pick the second card.
    app.session.combat.as_mut().unwrap().select(1);
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.phase, Phase::PlayerTurn);
    assert_eq!(ui.combat.cost_of(&ui.combat.hand[1]), 0);
    assert_eq!(ui.combat.cost_of(&ui.combat.hand[0]), 1);
}

#[test]
fn etching_needle_picks_a_card_by_click() {
    use gloam_core::card::CardId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::EtchingNeedle, CardId::Cut, CardId::Cut]);
    app.session.combat.as_mut().unwrap().combat.player.energy = 3;
    app.session.combat.as_mut().unwrap().select(0);
    key(&mut app, KeyCode::Enter);
    render(&mut app);
    click_hit(&mut app, Hit::EndTurn);
    assert!(matches!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingCard { .. }
    ));
    click_hit(&mut app, Hit::Card(0));
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.phase, Phase::PlayerTurn);
    assert_eq!(ui.combat.cost_of(&ui.combat.hand[0]), 0);
}

#[test]
fn second_breath_picks_an_incense_from_its_menu_and_keeps_it() {
    use gloam_core::card::CardId;
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::SecondBreath, CardId::Cut]);
    let c = &mut app.session.combat.as_mut().unwrap().combat;
    c.incense = [Some(IncenseId::Seedling), Some(IncenseId::Stone), None];
    c.player.energy = 3;
    app.session.combat.as_mut().unwrap().select(0);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingIncense
    );
    let text = render(&mut app);
    assert!(text.contains("Choose an incense"), "{text}");
    // Esc and end turn do nothing.
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'e');
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingIncense
    );
    // Seedling can't be picked: its menu's pick row is refused.
    key(&mut app, KeyCode::F(1));
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.session.combat.as_ref().unwrap().combat.phase,
        Phase::PickingIncense
    );
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::F(2));
    key(&mut app, KeyCode::Enter);
    let ui = app.session.combat.as_ref().unwrap();
    assert_eq!(ui.combat.phase, Phase::PlayerTurn);
    assert_eq!(ui.combat.player.block, 14);
    assert_eq!(ui.combat.incense[1], Some(IncenseId::Stone));
}

#[test]
fn a_card_that_needs_a_free_slot_or_an_incense_says_so_and_not_energy() {
    use gloam_core::card::CardId;
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    into_fight(&mut app);
    set_hand(&mut app, &[CardId::Censer, CardId::SecondBreath]);
    let c = &mut app.session.combat.as_mut().unwrap().combat;
    c.player.energy = 3;
    c.incense = [Some(IncenseId::Stone); 3];
    c.incense[0] = Some(IncenseId::Seedling);
    c.incense[1] = Some(IncenseId::Seedling);
    c.incense[2] = Some(IncenseId::Seedling);
    app.session.combat.as_mut().unwrap().play(0);
    app.session.combat.as_mut().unwrap().play(1);
    let log = &app.session.combat.as_ref().unwrap().log;
    assert_eq!(
        log.iter().filter(|l| l.contains("can't be played")).count(),
        2,
        "{log:?}"
    );
    assert!(log.iter().all(|l| !l.contains("energy")), "{log:?}");
}

#[test]
fn the_heirloom_locket_asks_for_a_card_and_will_not_be_put_off() {
    use gloam_core::ancient::{Boon, Gain};
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    app.session.run.offers = vec![Boon::gift(Gain::Relic(RelicId::HeirloomLocket))];
    key(&mut app, KeyCode::Enter);
    app.tick(view::PLANT_MS);
    assert!(
        app.session.picking.is_some(),
        "the card picker opens by itself"
    );
    let text = render(&mut app);
    assert!(text.contains("Make which card Innate?"), "{text}");
    // Esc and a right click do not close it, and say why.
    key(&mut app, KeyCode::Esc);
    assert!(app.session.picking.is_some());
    assert!(
        app.session
            .notice
            .as_deref()
            .is_some_and(|n| n.contains("Locket"))
    );
    mouse(&mut app, MouseEventKind::Down(MouseButton::Right), 10, 10);
    assert!(app.session.picking.is_some());
    // Choosing a card closes it and marks that card.
    key(&mut app, KeyCode::Enter);
    assert!(app.session.picking.is_none());
    assert_eq!(app.session.run.innate_pending, 0);
    assert_eq!(app.session.run.deck.iter().filter(|c| c.innate).count(), 1);
    assert!(app.session.run.deck[0].innate);
    assert_eq!(app.session.screen(), Screen::Map);
    // The deck shows it as Innate.
    ch(&mut app, 'd');
    let text = render(&mut app);
    assert!(text.contains("Innate"), "{text}");
}

#[test]
fn the_locket_picker_dims_junk_has_no_back_and_ignores_a_dimmed_card() {
    use gloam_core::ancient::{Boon, Gain};
    use gloam_core::card::CardRef;
    use gloam_core::relic::RelicId;
    let mut app = App::new(seed());
    app.session.run.deck.insert(0, CardRef::new(CardId::Doubt));
    app.session.run.offers = vec![Boon::gift(Gain::Relic(RelicId::HeirloomLocket))];
    key(&mut app, KeyCode::Enter);
    app.tick(view::PLANT_MS);
    assert!(app.session.picking.is_some());
    render(&mut app);
    assert!(
        !app.hits
            .iter()
            .any(|h| h.hit == Hit::Choice(app.session.run.deck.len())),
        "no Back button"
    );
    assert_eq!(
        app.session.entries().len(),
        app.session.run.deck.len(),
        "no Back entry"
    );
    assert!(!app.session.entries()[0].enabled, "the Doubt is dimmed");
    assert!(app.session.entries()[1].enabled);
    // Card 0 is the Doubt: a no-op with a notice, and the pick stays owed.
    app.cursor = 0;
    key(&mut app, KeyCode::Enter);
    assert!(app.session.picking.is_some());
    assert_eq!(app.session.run.innate_pending, 1);
    assert!(app.session.notice.is_some());
    assert!(!app.session.run.deck[0].innate);
    app.cursor = 1;
    key(&mut app, KeyCode::Enter);
    assert!(app.session.run.deck[1].innate);
    assert_eq!(app.session.run.innate_pending, 0);
}

// ---- the upgrade pop-up ---------------------------------------------------------

use gloam_core::relic::RelicId;
use gloam_core::rewards::Rewards;
use gloam_tui::upgrade::{CARD_MS, FLASH_MS, SHOW_MS};

/// Animations on, the Smith's Anvil claimed from the spoils: two attacks upgrade.
fn after_the_anvil() -> App {
    let mut app = App::new(seed());
    app.set_anim_speed(AnimSpeed::Normal);
    app.session.run.offers.clear();
    app.session.run.rewards = Some(Rewards {
        gold: None,
        cards: None,
        extra_cards: None,
        then_cards: None,
        relic: Some(RelicId::SmithsAnvil),
        incense: None,
    });
    app.session.rewards_open = true;
    render(&mut app);
    app.cursor = app
        .session
        .entries()
        .iter()
        .position(|e| e.choice == Command::RewardRelic)
        .expect("the relic is on offer");
    key(&mut app, KeyCode::Enter);
    app
}

fn current(app: &App) -> gloam_middle::event::UpgradedCard {
    app.upgrade_pop
        .as_ref()
        .expect("a pop-up")
        .current()
        .unwrap()
}

fn name_of(c: gloam_core::card::CardRef) -> String {
    c.def().display_name()
}

/// Animations on, at a rest site, the first card picked for an upgrade.
fn after_a_rest_upgrade(speed: AnimSpeed) -> App {
    let mut app = at_a_rest_site();
    app.set_anim_speed(speed);
    ch(&mut app, '2');
    key(&mut app, KeyCode::Enter); // the picker
    key(&mut app, KeyCode::Enter); // the preview
    key(&mut app, KeyCode::Enter); // do it
    app
}

#[test]
fn the_anvil_pops_up_each_card_with_the_relic_then_flashes_then_shows_the_plus() {
    let mut app = after_the_anvil();
    assert!(app.upgrade_pop.is_some());
    let up = current(&app);
    assert_eq!(up.by, Some(RelicId::SmithsAnvil));
    // The claim's own float plays under the pop-up at the same time.
    assert!(app.anim.floaters().next().is_some());

    // 1. The card as it was, with who did it.
    let text = render(&mut app);
    assert!(text.contains("Smith's Anvil upgrades"), "{text}");
    assert!(text.contains(&name_of(up.before)), "{text}");
    assert!(!text.contains(&name_of(up.after)), "{text}");
    assert!(text.contains("1/2"), "{text}");

    // 2. The flash: still the old card, with glints around it.
    app.tick(SHOW_MS + FLASH_MS / 4);
    let text = render(&mut app);
    assert!(text.contains('✦'), "{text}");
    assert!(!text.contains(&name_of(up.after)), "{text}");

    // 3. The upgraded card.
    app.tick(FLASH_MS);
    let text = render(&mut app);
    assert!(text.contains(&name_of(up.after)), "{text}");
    assert!(text.contains("Smith's Anvil upgrades"), "{text}");
    assert!(!text.contains('✦'), "{text}");

    // Then the second card plays, and then it is gone.
    app.tick(CARD_MS);
    assert_eq!(app.upgrade_pop.as_ref().unwrap().position().0, 2);
    assert!(render(&mut app).contains("2/2"));
    app.tick(CARD_MS);
    assert!(app.upgrade_pop.is_none());
    assert!(!render(&mut app).contains("Smith's Anvil upgrades"));
}

#[test]
fn the_text_that_changed_is_marked_on_the_upgraded_card() {
    use ratatui::style::Modifier;
    let mut app = after_the_anvil();
    app.tick(SHOW_MS + FLASH_MS);
    let buf = render_buf(&mut app);
    let marked = buf
        .content()
        .iter()
        .filter(|c| c.modifier.contains(Modifier::UNDERLINED) && c.fg == theme::SELECT)
        .count();
    assert!(marked > 0, "an upgraded number is marked");
    let mut app = after_the_anvil();
    app.tick(SHOW_MS - 1);
    let buf = render_buf(&mut app);
    assert!(
        buf.content()
            .iter()
            .all(|c| !c.modifier.contains(Modifier::UNDERLINED)),
        "nothing is marked on the old card"
    );
}

#[test]
fn a_key_moves_to_the_next_card_and_escape_skips_them_all() {
    let mut app = after_the_anvil();
    let screen = app.session.screen();
    ch(&mut app, 'x');
    assert_eq!(app.upgrade_pop.as_ref().unwrap().position().0, 2);
    assert!(render(&mut app).contains("2/2"));
    ch(&mut app, 'x');
    assert!(app.upgrade_pop.is_none(), "the last card ends it");
    assert_eq!(app.session.screen(), screen, "the keys did nothing else");

    let mut app = after_the_anvil();
    key(&mut app, KeyCode::Esc);
    assert!(app.upgrade_pop.is_none());
    assert!(!render(&mut app).contains("upgrades"));
}

#[test]
fn a_click_skips_a_card_too() {
    let mut app = after_the_anvil();
    click(&mut app, 3, 3);
    assert_eq!(app.upgrade_pop.as_ref().unwrap().position().0, 2);
}

#[test]
fn a_rest_site_upgrade_shows_the_card_with_no_relic() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Normal);
    let up = current(&app);
    assert_eq!(up.by, None);
    let text = render(&mut app);
    assert!(text.contains("Deal 6"), "{text}");
    assert!(!text.contains("upgrades"), "{text}");
    app.tick(SHOW_MS + FLASH_MS);
    let text = render(&mut app);
    assert!(text.contains("Deal 8"), "{text}");
    assert!(text.contains(&name_of(up.after)), "{text}");
    app.tick(CARD_MS);
    assert!(app.upgrade_pop.is_none());
    assert_eq!(app.session.screen(), Screen::Map, "the map carries on");
}

#[test]
fn fast_animations_play_the_card_in_half_the_time() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Fast);
    app.tick(CARD_MS / 2 - 1);
    assert!(app.upgrade_pop.is_some());
    app.tick(1);
    assert!(app.upgrade_pop.is_none());
}

#[test]
fn input_does_not_reach_the_screen_under_the_pop_up() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Normal);
    render(&mut app);
    assert_eq!(app.session.screen(), Screen::Map);
    let floor = app.session.run.position;
    // Enter would walk to the first room, and the mouse would click on it.
    key(&mut app, KeyCode::Enter);
    assert!(app.upgrade_pop.is_none(), "the press only skipped the card");
    assert_eq!(app.session.run.position, floor);
    assert_eq!(app.session.screen(), Screen::Map);

    // Moving the mouse and keys the pop-up takes go nowhere either.
    let mut app = after_a_rest_upgrade(AnimSpeed::Normal);
    mouse(&mut app, MouseEventKind::Moved, 10, 10);
    assert!(app.upgrade_pop.is_some());
    ch(&mut app, 'd'); // would open the deck
    assert_eq!(app.session.viewer.open, None);
}

#[test]
fn quitting_still_works_while_the_pop_up_plays() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Normal);
    app.handle_event(&Event::Key(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    )));
    assert!(app.confirm_quit);
}

#[test]
fn with_animations_off_there_is_no_pop_up() {
    let mut app = after_a_rest_upgrade(AnimSpeed::Off);
    assert!(app.upgrade_pop.is_none());
    assert!(app.session.run.deck[0].upgraded, "it still happened");
    assert!(!render(&mut app).contains("any key"));
    let mut app = App::new(seed());
    app.session.run.offers.clear();
    assert!(app.upgrade_pop.is_none());
}

#[test]
fn a_fight_never_shows_it() {
    let mut app = animated_fight(&[gloam_core::enemy::EnemyKind::MireLeech]);
    for _ in 0..3 {
        ch(&mut app, '1');
        key(&mut app, KeyCode::Enter);
        app.tick(300);
        assert!(app.upgrade_pop.is_none());
        assert!(!render(&mut app).contains("any key"));
    }
    ch(&mut app, 'e');
    app.tick(2000);
    assert!(app.upgrade_pop.is_none());
}

#[test]
fn clicking_life_incense_on_the_map_burns_it_and_heals() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    assert_eq!(app.session.screen(), Screen::Map);
    app.session.run.max_hp = 70;
    app.session.run.hp = 30;
    app.session.run.incense = [Some(IncenseId::Life), None, None];
    render(&mut app);
    click_hit(&mut app, Hit::Incense(0));
    let text = render(&mut app);
    assert!(app.incense_menu.is_some());
    assert!(text.contains("Burn") && text.contains("Discard"), "{text}");
    key(&mut app, KeyCode::Enter); // Burn, the first row
    assert!(app.incense_menu.is_none());
    assert_eq!(app.session.run.hp, 44);
    assert_eq!(app.session.run.incense, [None; 3]);
    assert!(app.session.notice.is_none());
}

#[test]
fn life_incense_at_full_hp_is_refused_with_a_notice_and_kept() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    app.session.run.hp = app.session.run.max_hp;
    app.session.run.incense = [None, Some(IncenseId::Life), None];
    key(&mut app, KeyCode::F(2));
    assert!(app.incense_menu.is_some(), "F2 opens it outside a fight");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.session.run.incense[1], Some(IncenseId::Life));
    let text = render(&mut app);
    assert!(text.contains("full HP"), "{text}");
}

#[test]
fn a_combat_only_incense_is_dim_outside_a_fight_and_cannot_be_burned() {
    use gloam_core::incense::IncenseId;
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    app.session.run.hp = 1;
    app.session.run.incense = [Some(IncenseId::Stone), None, None];
    render(&mut app);
    let buf = render_buf(&mut app);
    let icon = gloam_tui::icons::incense(IncenseId::Stone).to_string();
    assert!(
        count_fg(&buf, &icon, gloam_tui::theme::DIM) >= 1,
        "dim outside a fight"
    );
    click_hit(&mut app, Hit::Incense(0));
    let text = render(&mut app);
    assert!(text.contains("Discard"), "{text}");
    let labels: Vec<String> = app.incense_rows(0).into_iter().map(|r| r.1).collect();
    assert_eq!(labels, ["Discard", "Back"]);
    key(&mut app, KeyCode::Char('b')); // Back
    assert_eq!(app.session.run.incense[0], Some(IncenseId::Stone));
    assert_eq!(app.session.run.hp, 1);
}

#[test]
fn clicking_the_player_plays_a_waiting_self_card_and_clicking_elsewhere_does_not() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::Shroud, CardId::Shroud]);
    // Nothing waits: a click on yourself is nothing new.
    click_hit(&mut app, Hit::Player);
    assert_eq!((hand_len(&app), confirming(&app)), (2, None));
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(confirming(&app), Some(0));
    let text = render(&mut app);
    assert!(text.contains("click yourself"), "{text}");
    // The player is lit in the good colour while the card waits.
    let buf = render_buf(&mut app);
    assert!(
        (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .any(|(x, y)| buf[(x, y)].fg == theme::GOOD && x < 40),
        "the player is highlighted"
    );
    click_hit(&mut app, Hit::Enemy(0));
    assert_eq!(
        (hand_len(&app), confirming(&app)),
        (2, Some(0)),
        "an enemy is not it"
    );
    click_hit(&mut app, Hit::Player);
    assert_eq!((hand_len(&app), confirming(&app)), (1, None));
    assert!(app.session.combat.as_ref().unwrap().combat.player.block > 0);
}

#[test]
fn an_attack_on_every_enemy_waits_shows_each_hit_and_any_enemy_click_plays_it() {
    use gloam_core::card::CardId;
    use gloam_core::status::Status;
    let mut app = confirm_fight(true, &[CardId::EmberRain]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.player.energy = 3;
        c.enemies[1].statuses.add(Status::Vulnerable, 2);
    }
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(confirming(&app), Some(0));
    // (The lifted card covers the first enemy's line; the middle test checks its 3x3.)
    let text = render(&mut app);
    assert!(text.contains("Takes 4x3"), "{text}");
    assert!(text.contains("every enemy"), "{text}");
    let n = app.session.combat.as_ref().unwrap().combat.enemies.len();
    // Clicking yourself is not for this card; any enemy is.
    click_hit(&mut app, Hit::Player);
    assert_eq!(confirming(&app), Some(0));
    click_hit(&mut app, Hit::Enemy(n - 1));
    assert_eq!(confirming(&app), None);
    let c = &app.session.combat.as_ref().unwrap().combat;
    assert!(c.hand.is_empty());
    assert!(
        c.enemies.iter().all(|e| e.hp < e.max_hp),
        "all of them were hit"
    );
}

#[test]
fn an_attack_on_every_enemy_plays_at_once_with_the_option_off_and_cancel_keeps_it() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(false, &[CardId::EmberRain]);
    app.session.combat.as_mut().unwrap().combat.player.energy = 3;
    click_hit(&mut app, Hit::Card(0));
    assert_eq!((hand_len(&app), confirming(&app)), (0, None));
    let mut app = confirm_fight(true, &[CardId::EmberRain]);
    app.session.combat.as_mut().unwrap().combat.player.energy = 3;
    click_hit(&mut app, Hit::Card(0));
    assert_eq!(confirming(&app), Some(0));
    render(&mut app);
    click_hit(&mut app, Hit::Cancel);
    assert_eq!((hand_len(&app), confirming(&app)), (1, None));
}

#[test]
fn a_dead_enemy_is_not_lit_or_clickable_while_an_attack_on_all_waits() {
    use gloam_core::card::CardId;
    let mut app = confirm_fight(true, &[CardId::EmberRain]);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.player.energy = 3;
        c.enemies[0].hp = 0;
    }
    render(&mut app);
    click_hit(&mut app, Hit::Card(0));
    let text = render(&mut app);
    assert_eq!(text.matches("Takes ").count(), 1, "{text}");
    let ui = app.session.combat.as_ref().unwrap();
    assert!(!ui.confirm_hits_enemy(0) && ui.confirm_hits_enemy(1));
    assert!(!app.hits.iter().any(|h| h.hit == Hit::Enemy(0)));
}

#[test]
fn debt_shows_its_icon_and_explains_itself_on_hover() {
    use gloam_core::status::Status;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(Status::Debt, 12);
    let glyph = gloam_tui::icons::status_glyphs(Status::Debt);
    let text = render(&mut app);
    assert!(text.contains(&glyph) && text.contains("12"), "{text}");
    hover(&mut app, Hit::Player);
    app.tick(700);
    let text = render(&mut app);
    assert!(
        text.contains("Debt") && text.contains("You owe 12 gold"),
        "{text}"
    );
}

#[test]
fn debt_is_paid_from_the_spoils_and_the_spoils_screen_says_so() {
    use gloam_core::status::Status;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(Status::Debt, 5);
    let purse = app.session.run.gold;
    win_the_fight(&mut app);
    assert_eq!(app.session.screen(), Screen::Rewards);
    let text = render(&mut app);
    assert!(text.contains("Debt paid: 5 from the spoils."), "{text}");
    assert_eq!(app.session.run.gold, purse, "the purse is untouched");
}

#[test]
fn debt_beyond_the_spoils_comes_out_of_the_purse_and_the_rest_is_forgiven() {
    use gloam_core::status::Status;
    let mut app = App::new(seed());
    into_fight(&mut app);
    app.session
        .combat
        .as_mut()
        .unwrap()
        .combat
        .player
        .statuses
        .add(Status::Debt, 1000);
    app.session.run.gold = 30;
    win_the_fight(&mut app);
    let text = render(&mut app);
    assert!(text.contains("from your purse"), "{text}");
    assert!(text.contains("forgiven"), "{text}");
    assert_eq!(app.session.run.gold, 0, "never below 0");
}

#[test]
fn debt_in_a_lost_fight_is_not_paid_and_says_nothing() {
    use gloam_core::status::Status;
    let mut app = App::new(seed());
    into_fight(&mut app);
    {
        let c = &mut app.session.combat.as_mut().unwrap().combat;
        c.player.statuses.add(Status::Debt, 50);
        c.phase = Phase::Lost;
    }
    let purse = app.session.run.gold;
    key(&mut app, KeyCode::Enter);
    let text = render(&mut app);
    assert!(!text.contains("Debt paid"), "{text}");
    assert_eq!(app.session.run.gold, purse);
    assert_eq!(app.session.debt_paid, None);
}

// ---- Pin ---------------------------------------------------------------------

/// A fight where these cards are in hand and Pin keeps `pin` of them.
fn pin_fight(cards: &[CardId], pin: i32) -> App {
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

fn pin_phase(app: &App) -> Phase {
    app.session.combat.as_ref().unwrap().combat.phase
}

fn pin_kept(app: &App) -> Vec<u32> {
    app.session.combat.as_ref().unwrap().combat.kept.clone()
}

#[test]
fn pin_end_turn_asks_what_to_keep_with_a_hint_and_a_done_button() {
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
fn pin_keys_mark_unmark_and_finish() {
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
fn pin_mouse_marks_cards_and_the_done_button_finishes() {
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
fn pin_a_clean_finish_keeps_nothing_and_an_empty_hand_is_not_asked() {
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
fn pin_is_drawn_among_the_statuses_and_explained_in_the_library_words() {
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

// ---- library enemy animations -----------------------------------------------

fn library_anim_app() -> App {
    let mut app = menu_app();
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    ch(&mut app, '3');
    assert_eq!(app.session.library.tab, LibTab::Enemies);
    app.set_anim_speed(gloam_tui::anim::AnimSpeed::Normal);
    app
}

/// The label line under the picture, such as `idle (a: next)`.
fn library_anim_label(text: &str) -> String {
    text.lines()
        .find_map(|l| {
            let at = l.find("(a: next)")?;
            let head = &l[..at];
            Some(head.split_whitespace().last()?.to_string())
        })
        .unwrap_or_default()
}

/// The sprite's animation names in the order the library plays them: `idle` first.
fn library_anim_names(kind: gloam_core::enemy::EnemyKind) -> Vec<&'static str> {
    let mut names: Vec<&str> = gloam_tui::art::enemy_sprite(kind)
        .animations
        .iter()
        .map(|a| a.name)
        .collect();
    names.sort_by_key(|n| *n != "idle");
    names
}

#[test]
fn library_anim_idle_shows_first_and_a_steps_and_wraps() {
    let mut app = library_anim_app();
    let kind = app.library_enemies()[app.session.library.cursor];
    let names = library_anim_names(kind);
    assert!(names.len() > 1, "{names:?}");
    assert_eq!(library_anim_label(&render(&mut app)), "idle");
    for want in names.iter().skip(1) {
        ch(&mut app, 'a');
        assert_eq!(library_anim_label(&render(&mut app)), *want);
    }
    ch(&mut app, 'a');
    assert_eq!(library_anim_label(&render(&mut app)), "idle", "wraps");
}

#[test]
fn library_anim_moving_to_another_enemy_or_tab_resets_to_idle() {
    let mut app = library_anim_app();
    ch(&mut app, 'a');
    assert_ne!(library_anim_label(&render(&mut app)), "idle");
    app.tick(500);
    key(&mut app, KeyCode::Down);
    assert_eq!(library_anim_label(&render(&mut app)), "idle");
    assert_eq!(app.lib_ui.enemy_anim, 0);
    assert_eq!(app.lib_ui.enemy_anim_t0, app.clock);

    ch(&mut app, 'a');
    app.tick(500);
    ch(&mut app, '2');
    ch(&mut app, '3');
    assert_eq!(app.lib_ui.enemy_anim, 0);
    assert_eq!(app.lib_ui.enemy_anim_t0, app.clock, "starts now, not at 0");
    assert_eq!(library_anim_label(&render(&mut app)), "idle");
}

#[test]
fn library_anim_a_filter_change_that_swaps_the_enemy_resets() {
    let mut app = library_anim_app();
    ch(&mut app, 'a');
    app.tick(300);
    let before = app.library_enemies()[0];
    // `f` moves into the filter column; its first group is the sort. Down, space picks the
    // second sort (name), which puts another enemy under the same cursor.
    ch(&mut app, 'f');
    key(&mut app, KeyCode::Down);
    ch(&mut app, ' ');
    assert_eq!(app.session.library.cursor, 0);
    assert_ne!(
        app.library_enemies()[0],
        before,
        "the sort changed the first enemy"
    );
    assert_eq!(app.lib_ui.enemy_anim, 0);
    assert_eq!(app.lib_ui.enemy_anim_t0, app.clock);
}

#[test]
fn library_anim_off_shows_the_idle_picture() {
    let mut app = library_anim_app();
    let idle = render(&mut app);
    app.set_anim_speed(gloam_tui::anim::AnimSpeed::Off);
    let names = library_anim_names(app.library_enemies()[app.session.library.cursor]);
    for _ in 1..names.len() {
        ch(&mut app, 'a');
        app.tick(137);
        let text = render(&mut app);
        let label = library_anim_label(&text);
        assert_ne!(label, "idle");
        let picture = |t: &str| {
            t.lines()
                .filter(|l| !l.contains("(a: next)"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(picture(&text), picture(&idle), "{label} moved with Off");
    }
}

#[test]
fn library_anim_a_one_shot_holds_its_last_step_then_restarts() {
    let mut app = library_anim_app();
    // Find an enemy with an animation that does not loop.
    let found = app
        .library_enemies()
        .iter()
        .enumerate()
        .find_map(|(at, k)| {
            let sprite = gloam_tui::art::enemy_sprite(*k);
            library_anim_names(*k)
                .iter()
                .enumerate()
                .find_map(|(i, n)| {
                    let anim = sprite.animation(n)?;
                    (!anim.looped).then(|| {
                        let total: u64 = anim.steps.iter().map(|s| u64::from(s.ms)).sum();
                        (at, i, total)
                    })
                })
        });
    let (at, anim, total) = found.expect("some enemy has a one-shot animation");
    app.session.library.cursor = at;
    app.lib_ui.enemy_anim = anim;
    app.lib_ui.enemy_anim_t0 = app.clock;
    let start = render(&mut app);
    app.tick(total + 100);
    let held = render(&mut app);
    app.tick(600);
    assert_eq!(render(&mut app), held, "the last step holds");
    app.tick(200);
    assert_eq!(render(&mut app), start, "then it starts over");
}

#[test]
fn library_anim_frames_never_draw_over_the_details_column() {
    let mut app = library_anim_app();
    for at in 0..app.library_enemies().len() {
        app.session.library.cursor = at;
        app.lib_ui.enemy_anim = 0;
        let idle = render(&mut app);
        // `Moves` starts the details column; from its column on there is only text.
        let col = idle
            .lines()
            .find_map(|l| l.find("Moves").map(|b| l[..b].chars().count()))
            .expect("a Moves heading");
        let right = |t: &str| {
            t.lines()
                .map(|l| l.chars().skip(col).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let names = library_anim_names(app.library_enemies()[at]);
        for (i, name) in names.iter().enumerate() {
            for t in [0, 60, 120, 200, 300, 450, 700] {
                app.lib_ui.enemy_anim = i;
                app.lib_ui.enemy_anim_t0 = app.clock;
                app.tick(t);
                let text = render(&mut app);
                assert_eq!(right(&text), right(&idle), "enemy {at} {name} at {t}");
            }
        }
    }
}
