//! `NO_COLOR`: a frame with the switch on has no colours, and stays readable.

use crate::common::*;
use crate::shop::at_a_shop;
use ratatui::style::Modifier;

fn colors_in(app: &mut App, w: u16, h: u16) -> (usize, usize) {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| view::draw(app, f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut coloured = 0;
    let mut modified = 0;
    for y in 0..h {
        for x in 0..w {
            let cell = &buf[(x, y)];
            if cell.fg != Color::Reset || cell.bg != Color::Reset {
                coloured += 1;
            }
            if !cell.modifier.is_empty() {
                modified += 1;
            }
        }
    }
    (coloured, modified)
}

#[test]
fn a_combat_frame_with_no_color_has_no_colors() {
    let mut app = App::new(seed());
    into_fight(&mut app);
    let (with, _) = colors_in(&mut app, W, H);
    assert!(with > 0, "the normal frame is coloured");
    app.no_color = true;
    let (coloured, modified) = colors_in(&mut app, W, H);
    assert_eq!(coloured, 0);
    assert!(modified > 0, "bold and dim carry the meaning");
}

#[test]
fn a_shop_frame_with_no_color_has_no_colors() {
    let mut app = at_a_shop();
    app.no_color = true;
    assert_eq!(colors_in(&mut app, W, H).0, 0);
}

#[test]
fn the_selected_card_stays_visible_with_no_color() {
    // Bold text is everywhere, so count only what `strip_colors` adds for a filled
    // highlight: the reversed cells. The coloured frame has none of them (its highlight is
    // a colour), the stripped one must have some (the selected card and the badges).
    fn reversed(app: &mut App) -> usize {
        let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
        terminal.draw(|f| view::draw(app, f)).unwrap();
        let buf = terminal.backend().buffer();
        let is_reversed = |c: &&ratatui::buffer::Cell| c.modifier.contains(Modifier::REVERSED);
        buf.content.iter().filter(is_reversed).count()
    }
    let mut app = App::new(seed());
    into_fight(&mut app);
    let before = reversed(&mut app);
    app.no_color = true;
    let after = reversed(&mut app);
    assert!(
        after > before,
        "the highlight must become reversed: {before} -> {after}"
    );
}

#[test]
fn the_environment_value_is_read_per_no_color_org() {
    use std::ffi::OsStr;
    assert!(!theme::no_color_requested(None));
    assert!(!theme::no_color_requested(Some(OsStr::new(""))));
    assert!(theme::no_color_requested(Some(OsStr::new("1"))));
    assert!(theme::no_color_requested(Some(OsStr::new("anything"))));
}
