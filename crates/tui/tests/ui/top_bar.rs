//! The Top bar option: Large makes the bar's buttons two rows tall, for a finger, when the
//! screen has a row to spare.

use crate::common::*;
use gloam_middle::options::TOP_BAR;
use ratatui::layout::Rect;

fn on_map(large: bool) -> App {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    app.session.options.set(TOP_BAR, large as usize);
    app
}

fn region(app: &App, hit: Hit) -> Rect {
    app.hits
        .iter()
        .rev()
        .find(|h| h.hit == hit)
        .unwrap_or_else(|| panic!("no region for {hit:?}"))
        .rect
}

/// The row the map's frame starts on (its top-left corner).
fn map_top(text: &str) -> usize {
    text.lines()
        .position(|l| l.starts_with('╭'))
        .expect("the map's frame")
}

#[test]
fn large_buttons_are_two_rows_tall_when_there_is_room() {
    let mut app = on_map(true);
    let text = render_at(&mut app, W, H + 1);
    for hit in [Hit::MapButton, Hit::Deck, Hit::Options, Hit::RelicsLabel] {
        let r = region(&app, hit);
        assert_eq!((r.y, r.height), (0, 2), "{hit:?}");
    }
    let relic = region(&app, Hit::Relic(0));
    assert_eq!((relic.width, relic.height), (3, 2));
    assert_eq!(
        map_top(&text),
        2,
        "the body starts under the two rows\n{text}"
    );
}

#[test]
fn a_large_bar_pads_above_its_text() {
    let mut app = on_map(true);
    let text = render_at(&mut app, W, H + 1);
    let rows: Vec<&str> = text.lines().collect();
    assert!(
        !rows[0].contains("GLOAM") && !rows[0].contains("Map"),
        "{}",
        rows[0]
    );
    assert!(
        rows[1].contains("GLOAM") && rows[1].contains("Map"),
        "{}",
        rows[1]
    );
    assert!(
        rows[1].contains("Deck") && rows[1].contains("Relics"),
        "{}",
        rows[1]
    );
}

#[test]
fn large_falls_back_to_one_row_on_a_minimum_screen() {
    let mut app = on_map(true);
    let text = render_at(&mut app, W, H);
    for hit in [Hit::MapButton, Hit::Deck, Hit::Options, Hit::Relic(0)] {
        assert_eq!(region(&app, hit).height, 1, "{hit:?}");
    }
    assert_eq!(map_top(&text), 1);
}

#[test]
fn normal_is_one_row_however_tall_the_screen() {
    let mut app = on_map(false);
    let text = render_at(&mut app, W, 50);
    assert_eq!(region(&app, Hit::MapButton).height, 1);
    assert_eq!(region(&app, Hit::Relic(0)).width, 2);
    assert_eq!(map_top(&text), 1);
}

#[test]
fn the_options_menu_has_a_top_bar_row_that_toggles() {
    let mut app = on_map(false);
    ch(&mut app, 'o');
    let text = render(&mut app);
    assert!(
        text.contains("Top bar") && text.contains("Normal"),
        "{text}"
    );
    (0..4).for_each(|_| key(&mut app, KeyCode::Down));
    key(&mut app, KeyCode::Enter);
    assert!(app.session.options.large_bar());
    let text = render(&mut app);
    assert!(text.contains("Large"), "{text}");
}
