use super::{INTRO_MS, TITLE_ART, draw};
use crate::widgets::EYE;
use ratatui::{buffer::Buffer, layout::Rect, style::Color};

fn pictures(area: Rect) -> (Buffer, Buffer) {
    let mut from = Buffer::empty(area);
    let mut to = Buffer::empty(area);
    for x in area.left()..area.right() {
        from[(x, area.top())]
            .set_char('╴')
            .set_fg(Color::Rgb(90, 70, 124));
        to[(x, area.top())]
            .set_char('═')
            .set_fg(Color::Rgb(75, 90, 110));
        to[(x, area.bottom() - 1)].set_char('─');
    }
    (from, to)
}

fn frame(from: &Buffer, to: &Buffer, percent: u64, clock: u64) -> Buffer {
    let mut buf = to.clone();
    draw(
        &mut buf,
        from,
        to,
        INTRO_MS * percent / 100,
        INTRO_MS,
        clock,
    );
    buf
}

#[test]
fn preserves_both_endpoint_pictures() {
    let (from, to) = pictures(Rect::new(3, 4, 150, 40));
    assert_eq!(frame(&from, &to, 0, 500), from);
    assert_eq!(frame(&from, &to, 100, 500), to);
}

#[test]
fn samples_are_deterministic_across_supported_sizes() {
    for (width, height) in [(150, 40), (200, 50), (250, 70)] {
        let (from, to) = pictures(Rect::new(3, 4, width, height));
        for percent in [5, 10, 16, 20, 30, 37, 45, 55, 65, 74, 85, 95] {
            assert_eq!(
                frame(&from, &to, percent, 1_247),
                frame(&from, &to, percent, 1_247),
                "{width}x{height} at {percent}%"
            );
        }
    }
}

#[test]
fn falls_back_on_small_or_mismatched_areas() {
    let (from, to) = pictures(Rect::new(0, 0, 10, 5));
    assert_eq!(frame(&from, &to, 45, 500), to);
    let (_, large) = pictures(Rect::new(0, 0, 150, 40));
    assert_eq!(frame(&from, &large, 45, 500), large);
}

#[test]
fn logo_crumbles_during_zoom() {
    let (from, to) = pictures(Rect::new(0, 0, 150, 40));
    assert!(
        frame(&from, &to, 5, 500)
            .content()
            .iter()
            .any(|cell| cell.symbol() == "█")
    );
    assert!(
        !frame(&from, &to, 20, 500)
            .content()
            .iter()
            .any(|cell| cell.symbol() == "█")
    );
}

#[test]
fn toad_eyes_only_show_during_peek() {
    let (from, to) = pictures(Rect::new(0, 0, 150, 40));
    let has_eye = |percent, clock| {
        frame(&from, &to, percent, clock)
            .content()
            .iter()
            .any(|cell| cell.symbol().starts_with(EYE))
    };
    assert!(!has_eye(35, 500));
    assert!(has_eye(50, 500));
    assert!(!has_eye(52, 500));
    assert!(has_eye(55, 500));
    assert!(!has_eye(66, 500));
}

#[test]
fn toad_rises_in_a_populated_scene() {
    let (from, to) = pictures(Rect::new(0, 0, 150, 40));
    assert_ne!(frame(&from, &to, 40, 500), frame(&from, &to, 45, 500));
    let scene = frame(&from, &to, 50, 500);
    let painted = scene
        .content()
        .iter()
        .filter(|cell| cell.symbol() != " " || cell.bg != Color::Reset)
        .count();
    assert!(painted > scene.content().len() / 5);
}

/// How bright a picture is: the sum of every cell's colour channels.
fn light(buf: &Buffer) -> u64 {
    let channels = |c: Color| match c {
        Color::Rgb(r, g, b) => u64::from(r) + u64::from(g) + u64::from(b),
        _ => 0,
    };
    buf.content()
        .iter()
        .map(|cell| channels(cell.fg) + channels(cell.bg))
        .sum()
}

#[test]
fn the_dirt_goes_dark_and_only_then_does_the_next_screen_fade_in() {
    let area = Rect::new(5, 7, 150, 40);
    let (from, to) = pictures(area);
    let before = light(&frame(&from, &to, 70, 500));
    let sinking = light(&frame(&from, &to, 82, 500));
    assert!(
        sinking < before,
        "darker while sinking: {sinking} vs {before}"
    );
    // Black at the bottom of the dirt: nothing of the bog and nothing of the next screen.
    let black = frame(&from, &to, 90, 500);
    assert_eq!(light(&black), 0);
    assert!(black.content().iter().all(|cell| cell.symbol() == " "));
    // Then the next screen comes up out of it.
    let early = frame(&from, &to, 93, 500);
    let late = frame(&from, &to, 98, 500);
    let shown = |b: &Buffer| b.content().iter().filter(|c| c.symbol() == "═").count();
    assert!(
        shown(&early) > 0 && shown(&early) < shown(&late),
        "it fades in"
    );
    assert!(shown(&late) < usize::from(area.width), "not all at once");
}

#[test]
fn the_camera_ends_in_the_dirt_and_never_shows_the_next_screen_while_panning() {
    let area = Rect::new(0, 0, 150, 40);
    let (from, to) = pictures(area);
    for percent in [67, 72, 78, 84, 89] {
        let f = frame(&from, &to, percent, 500);
        assert!(
            f.content().iter().all(|c| c.symbol() != "═"),
            "{percent}% shows the next screen"
        );
    }
}

#[test]
fn lantern_flickers_at_fixed_progress() {
    let (from, to) = pictures(Rect::new(0, 0, 150, 40));
    let flame = |clock| {
        frame(&from, &to, 30, clock)
            .content()
            .iter()
            .find(|cell| cell.symbol() == "✦")
            .expect("the bog lantern should be visible")
            .fg
    };
    assert_ne!(flame(0), flame(1_600));
}

#[test]
#[ignore]
fn dump_frames() {
    let area = Rect::new(0, 0, 150, 40);
    let (_, to) = pictures(area);
    let mut from = Buffer::empty(area);
    let width = TITLE_ART
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0);
    let x = (area.width - width as u16) / 2;
    for (y, row) in TITLE_ART.iter().enumerate() {
        for (dx, glyph) in row.chars().enumerate() {
            from[(x + dx as u16, 1 + y as u16)].set_char(glyph);
        }
    }
    for percent in [0, 10, 25, 45, 55, 80] {
        println!("\n{percent}%");
        let buf = frame(&from, &to, percent, INTRO_MS * percent / 100);
        for row in buf.content().chunks(usize::from(area.width)) {
            println!(
                "{}",
                row.iter().map(|cell| cell.symbol()).collect::<String>()
            );
        }
    }
}
