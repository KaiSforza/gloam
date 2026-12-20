//! The way into a run: the title screen's reeds are zoomed in on until they fill the
//! screen with a bog, a Lantern Toad peeks out, and the camera pans down through the
//! water and mud, where the first screen of the run rises into view.
//!
//! This is only drawing. [`draw`] turns three things (the picture before, the picture
//! after, and how far along we are) into one picture; the animator decides when it plays.

use gloam_core::enemy::EnemyKind;
use ratatui::{
    buffer::{Buffer, Cell},
    style::{Color, Modifier, Style},
};

use super::title::{LANTERN, LANTERN_X, REEDS, REFLECTION, TITLE_ART};
use crate::{
    theme::{self, bold, fg, mix},
    widgets::{EYE, Tone, enemy_art, enemy_lines},
};

/// How long the whole thing takes at normal speed.
pub const INTRO_MS: u64 = 8_000;

const FROM_FADE_END: f32 = 0.10;
const LOGO_FADE_START: f32 = 0.04;
const LOGO_FADE_END: f32 = 0.16;
const ZOOM_END: f32 = 0.36;
const PEEK_END: f32 = 0.66;
const RISE_END: f32 = 0.30;
const SINK_START: f32 = 0.75;
const BLINK_CENTER: f32 = 0.54;
const WATERLINE: f32 = 0.62;
const MUD_LINE: f32 = 0.80;
const DIRT_LINE: f32 = 0.92;
/// The bog and what is under it: the camera sinks through all of it.
const WORLD_HEIGHT: f32 = 1.90;
/// The picture starts to go dark here, and is black at `PAN_END`, where the camera has
/// stopped in the deep dirt and the first screen of the run fades in.
const DARK_START: f32 = 0.74;
const PAN_END: f32 = 0.90;

const NIGHT: Color = Color::Rgb(9, 13, 25);
const HAZE: Color = Color::Rgb(40, 57, 69);
const SURFACE: Color = Color::Rgb(21, 42, 51);
const DEEP_WATER: Color = Color::Rgb(8, 18, 27);
const SILT: Color = Color::Rgb(43, 36, 38);
const CLAY: Color = Color::Rgb(47, 32, 33);
const LOAM: Color = Color::Rgb(16, 16, 23);

/// Draw the intro at `elapsed_ms` of `total_ms` into `buf`, which holds the picture of the
/// screen the player is going to (`to`) and has the same area as `from`, the picture of
/// the screen they came from (the title, or the new-run dialog). `clock_ms` keeps running
/// even when the intro is not, for the things that flicker (the lantern, ripples).
pub fn draw(
    buf: &mut Buffer,
    from: &Buffer,
    to: &Buffer,
    elapsed_ms: u64,
    total_ms: u64,
    clock_ms: u64,
) {
    if from.area != to.area
        || buf.area != to.area
        || to.area.width < 150
        || to.area.height < 40
        || elapsed_ms >= total_ms
    {
        buf.clone_from(to);
        return;
    }
    if elapsed_ms == 0 {
        buf.clone_from(from);
        return;
    }

    let p = (elapsed_ms as f32 / total_ms as f32).clamp(0.0, 1.0);
    let title_width = TITLE_ART
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0);
    let title_x = (i32::from(to.area.width) - title_width as i32) / 2;
    let view = Bog::new(to, title_x + LANTERN_X as i32, p, clock_ms);
    draw_backdrop(buf, &view);
    draw_water(buf, &view);
    draw_reeds(buf, &view, &FAR);
    draw_reeds(buf, &view, &MID);
    draw_lantern(buf, &view, p);
    if (ZOOM_END..PEEK_END).contains(&p) {
        draw_toad(buf, &view, fraction(p, ZOOM_END, PEEK_END));
    }
    draw_reeds(buf, &view, &NEAR);
    draw_underground(buf, &view);

    if p < LOGO_FADE_END {
        draw_logo(buf, &view, title_x, p);
    }
    if p < FROM_FADE_END {
        dissolve_from(buf, from, p);
    }
    if p >= DARK_START {
        darken(buf, ease(fraction(p, DARK_START, PAN_END)));
    }
    if p >= PAN_END {
        fade_in(buf, to, ease(fraction(p, PAN_END, 1.0)));
    }
}

struct Bog {
    width: i32,
    height: i32,
    water: i32,
    mud: i32,
    dirt: i32,
    bottom: i32,
    scroll: i32,
    lantern_x: i32,
    lantern_y: i32,
    zoom: f32,
    glow: f32,
    clock: u64,
}

impl Bog {
    fn new(to: &Buffer, lantern_x: i32, p: f32, clock: u64) -> Self {
        let height = i32::from(to.area.height);
        let rows = |fraction: f32| (height as f32 * fraction).round() as i32;
        let water = rows(WATERLINE);
        let bottom = rows(WORLD_HEIGHT);
        let zoom = 1.0 + 2.5 * ease(fraction(p, 0.0, ZOOM_END));
        let scroll =
            ((bottom - height) as f32 * ease(fraction(p, PEEK_END, PAN_END))).round() as i32;
        let lantern_y = water - rows(0.11 + 0.055 * (zoom - 1.0));
        let glow = wave(clock, 3_200) * 0.72 + wave(clock, 467) * 0.28;
        Self {
            width: i32::from(to.area.width),
            height,
            water,
            mud: rows(MUD_LINE),
            dirt: rows(DIRT_LINE),
            bottom,
            scroll,
            lantern_x,
            lantern_y,
            zoom,
            glow,
            clock,
        }
    }

    fn air_y(&self, world_y: i32, lag: f32) -> i32 {
        let height_above_water = (self.water - world_y).max(0) as f32;
        let retained = lag * height_above_water / self.water as f32;
        world_y - self.scroll + (self.scroll as f32 * retained).round() as i32
    }
}

fn fraction(p: f32, start: f32, end: f32) -> f32 {
    ((p - start) / (end - start)).clamp(0.0, 1.0)
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn wave(clock: u64, period: u64) -> f32 {
    let angle = (clock % period) as f32 / period as f32 * std::f32::consts::TAU;
    (1.0 - angle.cos()) * 0.5
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut bits = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663) ^ seed;
    bits = (bits ^ (bits >> 16)).wrapping_mul(0x7feb_352d);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x846c_a68b);
    bits ^ (bits >> 16)
}

fn local_cell(buf: &mut Buffer, x: i32, y: i32) -> Option<&mut Cell> {
    let area = buf.area;
    if x < 0 || x >= i32::from(area.width) || y < 0 || y >= i32::from(area.height) {
        return None;
    }
    Some(&mut buf[(area.x + x as u16, area.y + y as u16)])
}

fn paint(buf: &mut Buffer, x: i32, y: i32, glyph: char, style: Style) {
    if let Some(cell) = local_cell(buf, x, y) {
        cell.modifier = Modifier::empty();
        cell.set_char(glyph).set_style(style);
    }
}

fn draw_backdrop(buf: &mut Buffer, view: &Bog) {
    let area = buf.area;
    let drift = ((view.clock / 210) % view.width as u64) as i32;
    let glow_radius = view.height as f32 * (0.25 + view.glow * 0.035);
    for y in 0..view.height {
        let world_y = y + view.scroll;
        if world_y >= view.water {
            break;
        }
        let distance = (view.air_y(view.lantern_y, 0.04) - y).abs() as f32 * 1.75;
        let horizon = y as f32 / (view.water - view.scroll) as f32;
        for x in 0..view.width {
            let bank = (x as f32 / view.width as f32 - 0.5).abs() * 2.0;
            let haze = horizon * (0.56 - bank * 0.23);
            let bg = mix(NIGHT, HAZE, haze);
            let dx = (x - view.lantern_x).abs() as f32;
            let halo = ease((1.0 - dx.hypot(distance) / glow_radius).max(0.0));
            let bg = mix(bg, LANTERN, halo * (0.12 + view.glow * 0.10));
            let cell = &mut buf[(area.x + x as u16, area.y + y as u16)];
            cell.reset();
            cell.set_bg(bg).set_fg(bg);
            let mist_y = world_y + view.scroll / 7;
            let noise = hash((x - drift).rem_euclid(view.width), mist_y, 79);
            if noise.is_multiple_of(109) {
                cell.set_char('·').set_fg(mix(bg, HAZE, 0.8));
            } else if horizon > 0.55 && hash((x - drift) / 6, mist_y, 710).is_multiple_of(29) {
                cell.set_char('╌').set_fg(mix(bg, HAZE, 0.43));
            }
        }
    }
}

fn draw_water(buf: &mut Buffer, view: &Bog) {
    let area = buf.area;
    let drift = ((view.clock / 160) % view.width as u64) as i32;
    for world_y in view.water.max(view.scroll)..view.mud.min(view.scroll + view.height) {
        let y = world_y - view.scroll;
        let depth = fraction(world_y as f32, view.water as f32, view.mud as f32);
        let bg = mix(SURFACE, DEEP_WATER, depth);
        for x in 0..view.width {
            let cell = &mut buf[(area.x + x as u16, area.y + y as u16)];
            cell.reset();
            cell.set_bg(bg).set_fg(bg);
            let waver = (x + drift + world_y * 3).rem_euclid(view.width);
            let run = hash(waver / 5, world_y, 24);
            if (depth == 0.0 && run.is_multiple_of(3)) || run.is_multiple_of(12) {
                let glyph = ['─', '~', '≈', '∽'][(run >> 8) as usize % 4];
                cell.set_char(glyph)
                    .set_fg(mix(bg, HAZE, 0.8 - depth * 0.45));
            }
        }
    }
}

struct ReedLayer {
    seed: u32,
    scale: f32,
    density: i32,
    height: f32,
    lag: f32,
    glyph: char,
    color: Color,
}

const FAR: ReedLayer = ReedLayer {
    seed: 37,
    scale: 0.12,
    density: 3,
    height: 0.10,
    lag: 0.34,
    glyph: '╎',
    color: Color::Rgb(51, 61, 76),
};
const MID: ReedLayer = ReedLayer {
    seed: 233,
    scale: 0.43,
    density: 5,
    height: 0.13,
    lag: 0.18,
    glyph: '│',
    color: Color::Rgb(71, 64, 95),
};
const NEAR: ReedLayer = ReedLayer {
    seed: 543,
    scale: 1.0,
    density: 5,
    height: 0.19,
    lag: 0.05,
    glyph: '┃',
    color: REEDS,
};

fn draw_reeds(buf: &mut Buffer, view: &Bog, layer: &ReedLayer) {
    let scale = 1.0 + (view.zoom - 1.0) * layer.scale;
    let surface_y = view.water - view.scroll;
    if surface_y < -(view.height / 2) {
        return;
    }
    for slot in 0..view.width / layer.density {
        let bits = hash(slot, 0, layer.seed);
        let base_x = slot * layer.density + (bits % layer.density as u32) as i32;
        let x = view.lantern_x + ((base_x - view.lantern_x) as f32 * scale).round() as i32;
        if !(-6..view.width + 6).contains(&x) {
            continue;
        }
        // The foreground banks leave a window onto the lamp and the pool.
        if layer.scale >= MID.scale
            && ((x - toad_x(view)).abs() < 9 || (x - view.lantern_x).abs() < 4)
        {
            continue;
        }
        let variation = 0.42 + ((bits >> 12) % 100) as f32 / 100.0;
        let length = (view.height as f32 * layer.height * scale * variation).round() as i32;
        let foot = view.water - ((bits >> 5) % 3) as i32;
        let lean = if bits & 1 == 0 { -1 } else { 1 };
        let shade = mix(layer.color, NIGHT, ((bits >> 21) % 23) as f32 / 100.0);
        let head = view.air_y(foot - length, layer.lag);
        let foot = view.air_y(foot, layer.lag);
        for y in head.max(0)..foot.min(view.height) {
            let step = y - head;
            let bend = (foot - y) / 5 * lean;
            let glyph = match step {
                0 => '╷',
                1..=2 if bits & 4 != 0 => '▮',
                _ => layer.glyph,
            };
            paint(buf, x + bend, y, glyph, fg(shade));
            if step > 2 && scale > 2.0 {
                paint(buf, x + bend - lean, y, '▌', fg(mix(shade, NIGHT, 0.38)));
            }
            if step > 2 && (foot - y) % 8 == 4 {
                let blade = if lean < 0 { '╲' } else { '╱' };
                paint(buf, x + bend + lean, y - 1, blade, fg(shade));
                paint(buf, x + bend + lean * 2, y - 2, blade, fg(shade));
            }
        }
        draw_reed_reflection(buf, view, x, length, shade, bits);
    }
}

fn draw_reed_reflection(
    buf: &mut Buffer,
    view: &Bog,
    x: i32,
    length: i32,
    shade: Color,
    seed: u32,
) {
    let drift = ((view.clock / 115) % 12) as i32;
    for depth in 0..(length / 2).min(view.mud - view.water) {
        if (depth + drift + (seed % 3) as i32) % 3 == 2 {
            continue;
        }
        let y = view.water + depth - view.scroll;
        let sway = (depth + drift).rem_euclid(4) - 1;
        let color = mix(
            shade,
            DEEP_WATER,
            0.45 + depth as f32 / (view.mud - view.water) as f32 * 0.45,
        );
        paint(
            buf,
            x + sway,
            y,
            if depth % 2 == 0 { '╎' } else { '∽' },
            fg(color),
        );
    }
}

fn draw_lantern(buf: &mut Buffer, view: &Bog, p: f32) {
    if p < LOGO_FADE_START {
        return;
    }
    let x = view.lantern_x;
    let tint = fraction(p, LOGO_FADE_START, LOGO_FADE_END);
    let brass = fg(mix(mix(HAZE, LANTERN, tint), REFLECTION, view.glow * 0.22));
    let flame = bold(mix(mix(HAZE, theme::GOLD, tint), LANTERN, view.glow * 0.4));
    let top = view.air_y(view.lantern_y, 0.04);
    let foot = view.water - view.scroll;
    let (post, cage) = if view.zoom >= 2.0 {
        ('┃', ["  ╷  ", "╭─┴─╮", "│ ✦ │", "╰─┬─╯"])
    } else {
        ('│', ["  ╷  ", " ╭┴╮ ", " │✦│ ", " ╰┬╯ "])
    };
    for y in top + cage.len() as i32..foot {
        paint(buf, x, y, post, brass);
    }
    for (dy, row) in cage.iter().enumerate() {
        for (dx, glyph) in row.chars().enumerate().filter(|&(_, ch)| ch != ' ') {
            paint(
                buf,
                x + dx as i32 - 2,
                top + dy as i32,
                glyph,
                if glyph == '✦' { flame } else { brass },
            );
        }
    }
    let ripple = (view.clock / 135 % 8) as i32;
    let reflected_glow = wave(view.clock.saturating_sub(180), 3_200) * 0.18;
    for depth in 0..view.mud - view.water {
        let span = 1 + (depth + ripple) % 3;
        let fade = depth as f32 / (view.mud - view.water) as f32;
        let color = mix(
            mix(DEEP_WATER, REFLECTION, tint),
            DEEP_WATER,
            fade * 0.7 + reflected_glow,
        );
        for dx in -span..=span {
            if (dx + depth + ripple) % 4 != 2 {
                paint(
                    buf,
                    x + dx,
                    foot + depth,
                    if depth % 2 == 0 { '≈' } else { '─' },
                    fg(color),
                );
            }
        }
    }
}

fn toad_x(view: &Bog) -> i32 {
    view.lantern_x - view.width / 9
}

fn draw_toad(buf: &mut Buffer, view: &Bog, peek: f32) {
    let rise = ease(fraction(peek, 0.0, RISE_END));
    let sink = ease(fraction(peek, SINK_START, 1.0));
    let visible = (4.0 * (rise - sink)).round() as i32;
    let kind = EnemyKind::LanternToad;
    let x = toad_x(view);
    if visible > 0 {
        let art = enemy_art(kind);
        let width = art.iter().map(|row| row.chars().count()).max().unwrap_or(0) as i32;
        let blink_width = 0.018 + wave(view.clock, 613) * 0.014;
        let blink = (peek - BLINK_CENTER).abs() < blink_width;
        for (dy, line) in enemy_lines(art, kind, Tone::Normal)
            .iter()
            .take(visible as usize)
            .enumerate()
        {
            let y = view.water - visible + dy as i32;
            for (dx, (glyph, style)) in line
                .spans
                .iter()
                .flat_map(|span| span.content.chars().map(|glyph| (glyph, span.style)))
                .enumerate()
                .filter(|&(_, (glyph, _))| glyph != ' ')
            {
                let (glyph, style) = match glyph {
                    EYE if blink => ('─', fg(Color::Rgb(117, 130, 85))),
                    EYE => (
                        EYE,
                        bold(mix(
                            theme::SELECT,
                            theme::GOLD,
                            wave(view.clock, 670) * 0.45,
                        )),
                    ),
                    _ => (glyph, style),
                };
                paint(buf, x - width / 2 + dx as i32, y, glyph, style);
            }
        }
    }
    draw_toad_ripples(buf, view, x, peek, visible);
}

fn draw_toad_ripples(buf: &mut Buffer, view: &Bog, x: i32, peek: f32, visible: i32) {
    if visible == 0 && peek <= SINK_START {
        return;
    }
    let tick = (view.clock / 110 % 24) as i32;
    let fade = fraction(peek, 0.9, 1.0);
    let color = fg(mix(Color::Rgb(66, 108, 113), SURFACE, fade));
    for dy in 0..3 {
        let reach = 7 + dy * 3 + (tick + dy).rem_euclid(3);
        for dx in -reach..=reach {
            if (dy > 0 || dx.abs() > 4) && (dx + tick + 2 * dy).rem_euclid(7) < 3 {
                let glyphs = ['~', '≈', '∽', '─'];
                let glyph = glyphs[(dx + tick + dy).rem_euclid(4) as usize];
                paint(buf, x + dx, view.water + dy, glyph, color);
            }
        }
    }
    if peek > SINK_START {
        paint(buf, x + tick % 5 - 2, view.water + 1, '◦', color);
        paint(buf, x + (tick + 3) % 7 - 3, view.water, '°', color);
    }
}

fn draw_underground(buf: &mut Buffer, view: &Bog) {
    let area = buf.area;
    for world_y in view.mud.max(view.scroll)..view.bottom.min(view.scroll + view.height) {
        let y = world_y - view.scroll;
        for x in 0..view.width {
            let ripple = ((x / 8 + 4) % 9 - 4).abs() / 2;
            let clay_start = view.dirt + ripple;
            let clay_end = clay_start + view.height / 7 + (x / 19) % 3;
            let (bg, grit) = if world_y < clay_start {
                (SILT, Color::Rgb(84, 71, 68))
            } else if world_y < clay_end {
                (CLAY, Color::Rgb(91, 56, 52))
            } else {
                (LOAM, Color::Rgb(61, 55, 70))
            };
            let depth = fraction(world_y as f32, view.mud as f32, view.bottom as f32);
            let grain = hash(x, world_y, 813);
            let cell = &mut buf[(area.x + x as u16, area.y + y as u16)];
            cell.reset();
            cell.set_bg(mix(bg, LOAM, depth * 0.67)).set_fg(bg);
            let glyph = if world_y == clay_start || world_y == clay_end {
                if grain.is_multiple_of(5) { '·' } else { '╌' }
            } else if world_y == view.mud && hash(x / 4, world_y, 680).is_multiple_of(3) {
                '▂'
            } else {
                match grain % 27 {
                    0 => '∙',
                    1 => '◦',
                    2 | 3 => '·',
                    4 => '˙',
                    5 if world_y < clay_start => '░',
                    _ => ' ',
                }
            };
            cell.set_char(glyph).set_fg(mix(grit, LOAM, depth * 0.44));
        }
    }
    draw_buried_details(buf, view);
}

fn draw_buried_details(buf: &mut Buffer, view: &Bog) {
    let root_style = fg(Color::Rgb(85, 61, 55));
    for (index, anchor) in [0.11, 0.34, 0.63, 0.91].into_iter().enumerate() {
        let x = (view.width as f32 * anchor) as i32;
        let turn = if index % 2 == 0 { -1 } else { 1 };
        let start = view.mud + 1 + (index % 2) as i32;
        for dy in 0..view.height / 7 {
            let y = start + dy - view.scroll;
            let root_x = x + dy / 2 * turn;
            let diagonal = if turn < 0 { '╱' } else { '╲' };
            paint(
                buf,
                root_x,
                y,
                if dy % 2 == 0 { diagonal } else { '│' },
                root_style,
            );
            if dy == 2 || dy == 4 {
                let twig = if turn < 0 { '╲' } else { '╱' };
                paint(buf, root_x - turn, y + 1, twig, root_style);
                paint(buf, root_x - turn * 2, y + 2, twig, root_style);
            }
        }
    }

    let silt_y = view.mud + (view.dirt - view.mud) / 2;
    let clay_y = view.dirt + view.height / 9;
    let details: [(i32, i32, &[&str], Color); 4] = [
        (
            view.width / 5,
            silt_y,
            &["╭╮    ╭╮", "╰╴━━━━╶╯"],
            Color::Rgb(128, 113, 93),
        ),
        (
            view.width / 2,
            silt_y + 1,
            &["╭╮", "╰╯╲___"],
            Color::Rgb(111, 119, 124),
        ),
        (
            view.width * 3 / 4,
            clay_y,
            &[" ╭──╮", " │▪▪│", " ╰╥╥╯"],
            Color::Rgb(127, 110, 92),
        ),
        (
            view.width * 2 / 5,
            clay_y + 2,
            &["╰∿╮   ╭∿╯", "  ╰∿∿╯"],
            Color::Rgb(115, 71, 77),
        ),
    ];
    // Deeper down, where it is nearly dark: a few things nobody was meant to find.
    let deep = view.dirt + view.height / 2;
    let deeper: [(i32, i32, &[&str], Color); 5] = [
        (
            view.width / 6,
            deep,
            &["╭──╮", "│◦◦│", "╰╥╥╯"],
            Color::Rgb(96, 88, 78),
        ),
        (
            view.width * 3 / 5,
            deep + view.height / 6,
            &["  ╭╮", "╭─╯╰─╮", "╰─╮╭─╯", "  ╰╯"],
            Color::Rgb(92, 62, 68),
        ),
        (
            view.width / 3,
            deep + view.height / 3,
            &["╭╮╭╮╭╮╭╮", "╰╯╰╯╰╯╰╯"],
            Color::Rgb(98, 92, 84),
        ),
        (
            view.width * 5 / 6,
            deep + view.height / 2,
            &["∿∿╮", "  ╰∿∿╮", "     ╰∿"],
            Color::Rgb(110, 66, 72),
        ),
        (
            view.width / 2,
            deep + view.height * 3 / 4,
            &["◉  ◉", " ╰╯"],
            Color::Rgb(188, 150, 70),
        ),
    ];
    for (x, y, art, color) in details.into_iter().chain(deeper) {
        for (dy, row) in art.iter().enumerate() {
            for (dx, glyph) in row.chars().enumerate().filter(|&(_, ch)| ch != ' ') {
                paint(
                    buf,
                    x + dx as i32,
                    y + dy as i32 - view.scroll,
                    glyph,
                    fg(color),
                );
            }
        }
    }
}

fn draw_logo(buf: &mut Buffer, view: &Bog, x: i32, p: f32) {
    let cutoff = (fraction(p, LOGO_FADE_START, LOGO_FADE_END) * 1024.0) as u32;
    let flame = bold(mix(theme::GOLD, LANTERN, view.glow * 0.4));
    let lantern = fg(mix(LANTERN, REFLECTION, view.glow * 0.22));
    let ripple = wave(view.clock.saturating_sub(180), 3_200);
    let reflection = fg(mix(REFLECTION, Color::Rgb(0, 0, 0), ripple * 0.18));
    for (dy, row) in TITLE_ART.iter().enumerate() {
        for (dx, glyph) in row.chars().enumerate() {
            if glyph == ' ' || hash(dx as i32, dy as i32, 673) % 1024 < cutoff {
                continue;
            }
            let style = match glyph {
                '█' => bold(theme::ACCENT),
                '✦' => flame,
                _ if dy < 7 && dx.abs_diff(LANTERN_X) <= 1 => lantern,
                _ if dx == LANTERN_X => reflection,
                _ => fg(REEDS),
            };
            paint(buf, x + dx as i32, 1 + dy as i32, glyph, style);
        }
    }
}

fn dissolve_from(buf: &mut Buffer, from: &Buffer, p: f32) {
    let area = buf.area;
    let dissolve = (fraction(p, 0.0, FROM_FADE_END) * 1024.0) as u32;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if hash(i32::from(x - area.x), i32::from(y - area.y), 481) % 1024 >= dissolve {
                buf[(x, y)].clone_from(&from[(x, y)]);
            }
        }
    }
}

/// `color` `k` of the way to black. A color that is not RGB (the terminal's own) goes black
/// once it is more than half dark.
fn shade(color: Color, k: f32) -> Color {
    match color {
        Color::Rgb(r, g, b) => {
            let keep = 1.0 - k.clamp(0.0, 1.0);
            let dim = |c: u8| (f32::from(c) * keep).round() as u8;
            Color::Rgb(dim(r), dim(g), dim(b))
        }
        _ if k >= 0.5 => Color::Black,
        _ => color,
    }
}

/// The picture darkens to black as the camera sinks through the dirt.
fn darken(buf: &mut Buffer, k: f32) {
    let area = buf.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let cell = &mut buf[(x, y)];
            let (fg, bg) = (cell.fg, cell.bg);
            cell.set_fg(shade(fg, k)).set_bg(shade(bg, k));
        }
    }
}

/// Out of the black, the first screen of the run comes up cell by cell, brightening.
fn fade_in(buf: &mut Buffer, to: &Buffer, t: f32) {
    let area = buf.area;
    let reach = (t * 1024.0) as u32;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let cell = &mut buf[(x, y)];
            if hash(i32::from(x - area.x), i32::from(y - area.y), 977) % 1024 < reach {
                cell.clone_from(&to[(x, y)]);
                let (fg, bg) = (cell.fg, cell.bg);
                cell.set_fg(shade(fg, 1.0 - t)).set_bg(shade(bg, 1.0 - t));
            } else {
                cell.reset();
                cell.set_bg(Color::Black);
            }
        }
    }
}

#[cfg(test)]
mod tests;
