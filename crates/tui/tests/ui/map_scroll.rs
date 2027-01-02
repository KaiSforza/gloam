//! The map is bigger than the screen: it scrolls, follows the cursor, and every room is a
//! box of cells that answers a tap only where it shows.

use crate::common::*;
use ratatui::layout::Rect;

/// Draw at `w`x`h` and keep the cells.
fn draw_at(app: &mut App, w: u16, h: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    terminal.backend().buffer().clone()
}

/// The inside of the map's frame: from the `╭` on the left to the `╰` under it.
fn map_inner(buf: &Buffer) -> Rect {
    let area = buf.area;
    let top = (0..area.height)
        .find(|&y| buf[(0, y)].symbol() == "╭")
        .expect("the map's frame");
    let bottom = (top..area.height)
        .find(|&y| buf[(0, y)].symbol() == "╰")
        .expect("the frame's foot");
    let right = (1..area.width)
        .find(|&x| buf[(x, top)].symbol() == "╮")
        .expect("the frame's corner");
    Rect::new(1, top + 1, right - 1, bottom - top - 1)
}

fn on_map() -> App {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    assert_eq!(app.session.screen(), Screen::Map);
    app
}

fn region(app: &App, hit: Hit) -> Option<Rect> {
    app.hits.iter().rev().find(|h| h.hit == hit).map(|h| h.rect)
}

#[test]
fn the_start_rooms_show_when_the_act_begins() {
    let mut app = on_map();
    let buf = draw_at(&mut app, W, H);
    let inner = map_inner(&buf);
    let n = app.session.available_nodes().len();
    assert!(n > 0);
    for i in 0..n {
        let r = region(&app, Hit::Node(i)).unwrap_or_else(|| panic!("room {i} has no box"));
        assert_eq!((r.width, r.height), (7, 3), "a whole box for room {i}");
        assert!(inner.contains(r.as_position()), "{r:?} inside {inner:?}");
    }
}

#[test]
fn the_wheel_scrolls_the_map_not_the_cursor() {
    let mut app = on_map();
    let buf = draw_at(&mut app, W, H);
    let inner = map_inner(&buf);
    let before = app.session.ui.map_scroll.offset;
    assert!(before > 0, "the first floor is at the foot of a tall map");
    let cursor = app.cursor;
    mouse(&mut app, MouseEventKind::ScrollUp, inner.x + 5, inner.y + 5);
    assert!(app.session.ui.map_scroll.offset < before);
    assert_eq!(app.cursor, cursor);
    draw_at(&mut app, W, H);
    assert!(
        app.session.ui.map_scroll.offset < before,
        "drawing again does not undo the scroll"
    );
}

#[test]
fn page_up_scrolls_a_viewport() {
    let mut app = on_map();
    let buf = draw_at(&mut app, W, H);
    let inner = map_inner(&buf);
    let before = app.session.ui.map_scroll.offset;
    assert!(before > 0, "it starts scrolled down to the first floor");
    key(&mut app, KeyCode::PageUp);
    let moved = before - app.session.ui.map_scroll.offset;
    assert_eq!(moved, before.min(inner.height as usize));
    key(&mut app, KeyCode::PageDown);
    assert_eq!(app.session.ui.map_scroll.offset, before);
}

#[test]
fn a_room_half_in_view_is_clickable_only_where_it_shows() {
    let mut app = on_map();
    let buf = draw_at(&mut app, W, H);
    let inner = map_inner(&buf);
    let map = app.session.run.map.clone();
    let boss = map.boss();
    // Scroll so the top of the map is just off the frame: the boss's box (rows 0..3) loses
    // its first row, and nothing above it is left.
    app.session.ui.map_scroll.offset = 1;
    draw_at(&mut app, W, H);
    let r = region(&app, Hit::MapNode(boss)).expect("the boss still shows");
    assert_eq!((r.y, r.height), (inner.y, 2));
    // Scrolled further, the boss is gone and has no region at all.
    app.session.ui.map_scroll.offset = 3;
    draw_at(&mut app, W, H);
    assert_eq!(region(&app, Hit::MapNode(boss)), None);
}

#[test]
fn a_tall_terminal_shows_the_whole_map() {
    let mut app = on_map();
    let buf = draw_at(&mut app, W, 80);
    let inner = map_inner(&buf);
    let scroll = app.session.ui.map_scroll;
    assert_eq!((scroll.offset, scroll.max_offset()), (0, 0));
    // No scroll bar: the frame's right edge is the plain border all the way down.
    for y in inner.y..inner.bottom() {
        assert_eq!(buf[(inner.right(), y)].symbol(), "│", "row {y}");
    }
    mouse(
        &mut app,
        MouseEventKind::ScrollDown,
        inner.x + 5,
        inner.y + 5,
    );
    assert_eq!(app.session.ui.map_scroll.offset, 0);
}

#[test]
fn a_long_map_has_a_scroll_bar() {
    let mut app = on_map();
    let buf = draw_at(&mut app, W, H);
    let inner = map_inner(&buf);
    let edge: String = (inner.y..inner.bottom())
        .map(|y| buf[(inner.right(), y)].symbol().to_string())
        .collect();
    assert_ne!(
        edge,
        "│".repeat(inner.height as usize),
        "a bar on the right edge"
    );
}

#[test]
fn a_new_act_follows_its_start_rooms() {
    let mut app = on_map();
    draw_at(&mut app, W, H);
    app.session.ui.map_scroll.offset = 0;
    draw_at(&mut app, W, H);
    // The next act: a new map, not set out on yet.
    let run = &mut app.session.run;
    run.act = 2;
    run.map = gloam_core::map::Map::generate(
        &mut Seed::from_bits(99).stream(gloam_core::seed::Stream::Map),
    );
    run.position = None;
    run.visited.clear();
    app.cursor = 0;
    let buf = draw_at(&mut app, W, H);
    let inner = map_inner(&buf);
    for i in 0..app.session.available_nodes().len() {
        let r = region(&app, Hit::Node(i)).unwrap_or_else(|| panic!("act 2 room {i}"));
        assert_eq!(r.height, 3, "room {i} whole");
        assert!(inner.contains(r.as_position()));
    }
}

#[test]
fn the_cursor_room_is_lit_across_its_box() {
    let mut app = on_map();
    let buf = draw_at(&mut app, W, H);
    let r = region(&app, Hit::Node(app.cursor)).expect("the cursor room");
    let (tx, ty) = (r.x + 2, r.y + 1);
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            if y == ty && (tx..tx + 3).contains(&x) {
                continue; // the token itself keeps the selection color
            }
            assert_eq!(buf[(x, y)].bg, theme::MAP_BOX, "cell {x},{y}");
        }
    }
}

// ---- confirm mode ------------------------------------------------------------------

use gloam_middle::options::CONFIRM_CARDS;
use gloam_middle::text::screens::map as words;

fn tap_room(app: &mut App, i: usize) {
    draw_at(app, W, H);
    click_hit(app, Hit::Node(i));
}

fn confirming() -> App {
    let mut app = on_map();
    let _ = app.session.apply(Command::StepSetting(CONFIRM_CARDS));
    assert!(app.session.options.confirm_cards());
    assert!(
        app.session.available_nodes().len() >= 2,
        "two rooms to pick from"
    );
    app
}

#[test]
fn with_confirm_off_one_tap_enters_the_room() {
    let mut app = on_map();
    tap_room(&mut app, 0);
    assert_ne!(app.session.screen(), Screen::Map);
}

#[test]
fn with_confirm_on_the_first_tap_selects_and_the_second_enters() {
    let mut app = confirming();
    let room = app.session.available_nodes()[1];
    tap_room(&mut app, 1);
    assert_eq!(app.session.screen(), Screen::Map);
    assert_eq!(app.cursor, 1);
    assert_eq!(app.map_armed.map(|(_, id)| id), Some(room));
    let text = render(&mut app);
    assert!(text.contains(words::TAP_AGAIN), "{text}");
    tap_room(&mut app, 1);
    assert_ne!(app.session.screen(), Screen::Map);
    assert_eq!(app.session.run.position, Some(room));
}

#[test]
fn a_tap_on_another_room_moves_the_selection() {
    let mut app = confirming();
    tap_room(&mut app, 0);
    tap_room(&mut app, 1);
    assert_eq!(
        app.session.screen(),
        Screen::Map,
        "a first tap on the other room"
    );
    assert_eq!(app.cursor, 1);
    tap_room(&mut app, 1);
    assert_ne!(app.session.screen(), Screen::Map);
}

#[test]
fn go_enters_the_selected_room() {
    let mut app = confirming();
    let room = app.session.available_nodes()[1];
    tap_room(&mut app, 1);
    draw_at(&mut app, W, H);
    click_hit(&mut app, Hit::MapGo);
    assert_eq!(app.session.run.position, Some(room));
}

#[test]
fn an_old_selection_never_enters_by_itself() {
    let mut app = confirming();
    tap_room(&mut app, 0);
    // The keys move the choice away: the room tapped before is a first tap again.
    key(&mut app, KeyCode::Right);
    assert_eq!(app.map_armed, None);
    tap_room(&mut app, 0);
    assert_eq!(app.session.screen(), Screen::Map);
    // A selection made before you moved on is not one on the next floor.
    let room = app.session.available_nodes()[0];
    app.map_armed = Some((app.session.run.position, room));
    let run = &mut app.session.run;
    run.position = Some(room);
    run.visited.push(room);
    app.cursor = 0;
    let next = app.session.available_nodes();
    assert!(!next.is_empty());
    let text = render(&mut app);
    assert!(!text.contains(words::TAP_AGAIN), "no stale prompt\n{text}");
    tap_room(&mut app, 0);
    assert_eq!(
        app.session.run.position,
        Some(room),
        "a first tap: nothing entered"
    );
}

// ---- review fixes: the viewer's own scroll, what the map follows, stale selections ----

/// Walk `floors` floors up the map by hand, always taking the first room on offer.
fn walk(app: &mut App, floors: usize) {
    (0..floors).for_each(|_| {
        let next = app.session.available_nodes()[0];
        let run = &mut app.session.run;
        run.position = Some(next);
        run.visited.push(next);
    });
    app.cursor = 0;
}

fn shows_whole(app: &App, hit: Hit) -> bool {
    region(app, hit).is_some_and(|r| r.height == 3)
}

#[test]
fn the_map_viewer_scrolls_over_the_map_screen() {
    let mut app = on_map();
    // The cursor off the first room: the map screen under the viewer follows it, the
    // viewer follows where you stand.
    key(&mut app, KeyCode::Right);
    draw_at(&mut app, W, H);
    ch(&mut app, 'm');
    assert!(
        app.session.ui.viewer.open.is_some(),
        "the map viewer is open"
    );
    draw_at(&mut app, W, H);
    let boss = app.session.run.map.boss();
    assert_eq!(
        region(&app, Hit::MapNode(boss)),
        None,
        "the boss starts out of view"
    );
    key(&mut app, KeyCode::Home);
    draw_at(&mut app, W, H);
    draw_at(&mut app, W, H);
    assert!(
        region(&app, Hit::MapNode(boss)).is_some(),
        "Home shows the boss"
    );
}

#[test]
fn the_map_viewer_reopens_on_where_you_stand() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let here = app.session.run.position.expect("in a room");
    ch(&mut app, 'm');
    draw_at(&mut app, W, H);
    key(&mut app, KeyCode::Home);
    draw_at(&mut app, W, H);
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'm');
    draw_at(&mut app, W, H);
    assert!(
        region(&app, Hit::MapNode(here)).is_some(),
        "the room you are in shows"
    );
}

#[test]
fn a_smaller_screen_follows_the_rooms_again() {
    let mut app = on_map();
    draw_at(&mut app, W, 80);
    draw_at(&mut app, W, H);
    (0..app.session.available_nodes().len())
        .for_each(|i| assert!(shows_whole(&app, Hit::Node(i)), "room {i} after a resize"));
}

#[test]
fn the_floors_ahead_show_all_the_way_up() {
    let mut app = on_map();
    draw_at(&mut app, W, H);
    (1..12).for_each(|n| {
        walk(&mut app, 1);
        let buf = draw_at(&mut app, W, H);
        let inner = map_inner(&buf);
        let map = &app.session.run.map;
        let floor = map.node(app.session.run.position.unwrap()).floor;
        // Five floors up from where you stand (or the top of the map) are in view.
        let ahead = (floor + 5).min(map.floor_count() - 1);
        map.floor_nodes(ahead).into_iter().for_each(|id| {
            let r = region(&app, Hit::MapNode(id)).or_else(|| {
                let i = app
                    .session
                    .available_nodes()
                    .iter()
                    .position(|&a| a == id)?;
                region(&app, Hit::Node(i))
            });
            assert!(
                r.is_some_and(|r| inner.contains(r.as_position())),
                "step {n}: floor {ahead}"
            );
        });
    });
}

#[test]
fn pointing_at_a_room_does_not_scroll_the_map() {
    let mut app = on_map();
    let buf = draw_at(&mut app, W, H);
    let inner = map_inner(&buf);
    mouse(&mut app, MouseEventKind::ScrollUp, inner.x + 5, inner.y + 5);
    draw_at(&mut app, W, H);
    let before = app.session.ui.map_scroll.offset;
    let last = app.session.available_nodes().len() - 1;
    let (x, y) = center_of(&app, Hit::Node(last));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    draw_at(&mut app, W, H);
    assert_eq!(app.session.ui.map_scroll.offset, before);
}

#[test]
fn a_trip_to_the_rewards_forgets_the_selection() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    crate::previews::win_the_fight(&mut app);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Map);
    let _ = app.session.apply(Command::StepSetting(CONFIRM_CARDS));
    tap_room(&mut app, 0);
    assert!(app.armed_room().is_some());
    render(&mut app);
    click_hit(&mut app, Hit::Rewards);
    assert_eq!(app.session.screen(), Screen::Rewards);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.session.screen(), Screen::Map);
    tap_room(&mut app, 0);
    assert_eq!(app.session.screen(), Screen::Map, "a first tap again");
}

#[test]
fn pointing_at_another_room_keeps_the_selection_where_it_is() {
    let mut app = confirming();
    let room = app.session.available_nodes()[0];
    tap_room(&mut app, 0);
    let (x, y) = center_of(&app, Hit::Node(1));
    mouse(&mut app, MouseEventKind::Moved, x, y);
    assert_eq!(app.cursor, 0, "the cursor stays on the chosen room");
    draw_at(&mut app, W, H);
    click_hit(&mut app, Hit::MapGo);
    assert_eq!(app.session.run.position, Some(room));
}

#[test]
fn a_new_run_forgets_the_selection() {
    let mut app = confirming();
    tap_room(&mut app, 0);
    app.back_to_menu();
    app.start_run();
    take_first_boon(&mut app);
    let text = render(&mut app);
    assert!(!text.contains(words::TAP_AGAIN), "{text}");
    tap_room(&mut app, 0);
    assert_eq!(app.session.screen(), Screen::Map, "a first tap again");
}

#[test]
fn switching_confirm_off_drops_the_selection() {
    let mut app = confirming();
    tap_room(&mut app, 0);
    let _ = app.session.apply(Command::StepSetting(CONFIRM_CARDS));
    let text = render(&mut app);
    assert!(!text.contains(words::TAP_AGAIN), "{text}");
    assert_eq!(app.armed_room(), None);
}
