//! The relics in a window of their own: `R`, or a tap on the top bar's relics.

use crate::common::*;
use gloam_middle::text::screens::relics as words;

fn on_map() -> App {
    let mut app = App::new(seed());
    take_first_boon(&mut app);
    assert_eq!(app.session.screen(), Screen::Map);
    app
}

fn is_open(app: &App) -> bool {
    app.session.ui.viewer.open == Some(Overlay::Relics)
}

#[test]
fn r_opens_the_relics_window_on_the_map_and_in_a_fight() {
    let mut app = on_map();
    ch(&mut app, 'R');
    assert!(is_open(&app));
    key(&mut app, KeyCode::Esc);
    assert!(!is_open(&app));

    let mut app = App::new(seed());
    into_fight(&mut app);
    ch(&mut app, 'R');
    assert!(is_open(&app));
}

#[test]
fn a_tap_on_a_relic_icon_or_the_word_opens_it() {
    let mut app = on_map();
    render(&mut app);
    click_hit(&mut app, Hit::Relic(0));
    assert!(is_open(&app));
    key(&mut app, KeyCode::Esc);
    render(&mut app);
    click_hit(&mut app, Hit::RelicsLabel);
    assert!(is_open(&app));
}

#[test]
fn it_lists_every_relic() {
    let mut app = on_map();
    ch(&mut app, 'R');
    let text = render(&mut app);
    assert!(text.contains(words::TITLE), "{text}");
    for r in app.session.run.relics.clone() {
        assert!(text.contains(r.name()), "{} missing\n{text}", r.name());
        let first = r.description().split_whitespace().next().unwrap();
        assert!(text.contains(first), "{first} of {}\n{text}", r.name());
    }
}

#[test]
fn no_relics_says_so() {
    let mut app = on_map();
    app.session.run.relics.clear();
    ch(&mut app, 'R');
    let text = render(&mut app);
    assert!(text.contains(words::NONE_YET), "{text}");
}

#[test]
fn a_long_list_scrolls_and_esc_closes() {
    let mut app = on_map();
    app.session.run.relics = RelicId::ALL.iter().copied().take(30).collect();
    ch(&mut app, 'R');
    render(&mut app);
    let (x, y) = (W / 2, H / 2);
    mouse(&mut app, MouseEventKind::ScrollDown, x, y);
    assert!(
        app.session.ui.viewer.grid.offset > 0,
        "the wheel scrolls the list"
    );
    assert!(is_open(&app), "and leaves it open");
    key(&mut app, KeyCode::PageDown);
    let paged = app.session.ui.viewer.grid.offset;
    key(&mut app, KeyCode::Home);
    assert!(app.session.ui.viewer.grid.offset < paged);
    let text = render(&mut app);
    assert!(text.contains(app.session.run.relics[0].name()), "{text}");
    key(&mut app, KeyCode::Esc);
    assert!(!is_open(&app));
}

#[test]
fn the_map_panel_no_longer_lists_relics() {
    let mut app = on_map();
    let text = render(&mut app);
    for r in app.session.run.relics.clone() {
        assert!(
            !text.contains(r.name()),
            "{} on the map panel\n{text}",
            r.name()
        );
    }
}
