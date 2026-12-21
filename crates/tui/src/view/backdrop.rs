//! Low-contrast, background-color-only scenery behind the run UI.

use crate::widgets::CARD_H;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Color;

const SKETCH_WIDTH: f32 = 150.0;
const SKETCH_BLACK_ROW: f32 = 25.0;
const BLACK: Color = Color::Rgb(0, 0, 0);
const AMBIENT_STEP_MS: u64 = 125;

type Landscape = fn(f32, f32, f32) -> f32;

pub(super) fn draw(f: &mut Frame, body: Rect, act: u32, clock: Option<u64>) {
    let (landscape, palette): (Landscape, [u8; 3]) = match act {
        1 => (mire, [26, 35, 21]),
        2 => (barrow, [29, 26, 38]),
        3 => (ashfall, [40, 27, 25]),
        _ => return,
    };
    let time =
        (clock.unwrap_or_default() / AMBIENT_STEP_MS) as f32 * (AMBIENT_STEP_MS as f32 / 1_000.0);
    // Reserve a full card's height, including the raised hand, at every terminal size.
    let landscape_rows = body.height.saturating_sub(CARD_H);
    let buffer = f.buffer_mut();
    for row in 0..body.height {
        let y = 1.0 + f32::from(row) * (SKETCH_BLACK_ROW - 1.0) / f32::from(landscape_rows.max(1));
        let fade = ((SKETCH_BLACK_ROW - y) / 12.0).clamp(0.0, 1.0).powf(1.6);
        for col in 0..body.width {
            let background = if row >= landscape_rows {
                BLACK
            } else {
                let x = f32::from(col) * SKETCH_WIDTH / f32::from(body.width);
                let edge = (0.24 + (x - SKETCH_WIDTH / 2.0).abs() / 48.0).min(1.0);
                let shade = landscape(x, y, time).clamp(0.0, 1.0) * fade * edge;
                let [r, g, b] = palette.map(|channel| (f32::from(channel) * shade).round() as u8);
                Color::Rgb(r, g, b)
            };
            buffer[(body.x + col, body.y + row)].set_bg(background);
        }
    }
}

fn mire(x: f32, y: f32, time: f32) -> f32 {
    const REEDS: [(f32, f32, f32); 8] = [
        (3.0, 17.0, 7.0),
        (9.0, 14.0, 9.0),
        (15.0, 18.0, 6.0),
        (22.0, 17.0, 7.0),
        (123.0, 17.0, 7.0),
        (132.0, 15.0, 8.0),
        (139.0, 16.0, 8.0),
        (145.0, 18.0, 6.0),
    ];
    let horizon = 14.0 + (x / 11.0).sin() * 1.6 + (x / 5.0).sin() * 0.6;
    let mut shade = if y > horizon { 0.30 } else { 0.13 };
    let fog = (1.0 - (y - horizon - 2.0).abs() / 5.0).max(0.0);
    shade += fog * (0.19 + 0.10 * ((x - time / 3.0) / 10.0).sin());
    for (base, start, length) in REEDS {
        let rise = (start + length - y) / length;
        if !(0.0..=1.0).contains(&rise) {
            continue;
        }
        let lean = if base < SKETCH_WIDTH / 2.0 { 2.0 } else { -2.0 };
        let distance = (x.round() - base - (rise * lean).round()).abs();
        if distance == 0.0 || ((0.4..0.85).contains(&rise) && distance == (rise * 3.0).round()) {
            shade += 0.37;
        }
    }
    shade
}

fn barrow(x: f32, y: f32, time: f32) -> f32 {
    let mortar = (y as u16).is_multiple_of(5);
    let stone = ((x / 9.0) as u16 + u16::from(mortar)) % 2;
    let mut shade = 0.14 + f32::from(stone) * 0.06;
    for center in [14.0, 38.0, 112.0, 136.0] {
        let arch = ((x - center) / 11.0).hypot(((y - 13.0) / 8.0).min(0.0));
        if (0.85..1.1).contains(&arch) {
            shade += 0.56;
        } else if arch < 0.8 {
            shade *= 0.3;
        }
    }
    let alcove = (1.0 - ((x - 14.0) / 7.0).hypot((y - 14.0) / 4.0)).max(0.0);
    shade + alcove * (0.15 + 0.06 * (time * std::f32::consts::TAU / 9.0).cos())
}

fn ashfall(x: f32, y: f32, time: f32) -> f32 {
    let far = 13.0 + (x / 8.0).sin() * 2.3 + (x / 3.4).sin() * 1.2;
    let near = 18.0 + (x / 12.0).cos() * 2.0 + (x / 4.5).sin() * 1.3;
    let mut shade = if y >= far { 0.31 } else { 0.12 };
    if y >= near {
        shade += 0.24;
    }
    if (y - near).abs() < 0.6 {
        shade += 0.13;
    }
    for fleck in 0..8 {
        let fall = (time * 0.45 + fleck as f32 * 3.7) % 16.0;
        let side = if fleck < 4 { 2 } else { 113 };
        let ash_x = side + (fleck * 7) % 28 + (fall / 3.0) as u16;
        let ash_y = 3 + fall as u16;
        if x.round() as u16 == ash_x && y.round() as u16 == ash_y {
            shade += 0.20;
        }
    }
    shade
}
