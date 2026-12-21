//! How an enemy leaves the stage.
//!
//! Each ancient's act has its own way for an enemy to die: in the Mire (the Lamplighter) the
//! picture gutters like a lamp and goes out, in the Barrow (the Gravewarden) it breaks into
//! chunks that fall and pile up as rubble, and in the Ashfall (Mother Ashweather) it burns down
//! to ash that blows away. A boss gets a longer, more detailed version. An enemy that runs away
//! does not die at all: it hops off to the right (see [`flee_shift`]).
//!
//! The frames are made from the enemy's art and a progress `p` (0 = whole, 1 = gone). They have
//! the same size as the art, and the same `p` always gives the same frame.

use super::Ms;
use crate::libview::{enemy_home, enemy_tier};
use gloam_core::ancient::Ancient;
use gloam_core::enemy::EnemyKind;
use gloam_core::rewards::RoomKind;

/// How an enemy leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// It dies, in its act's way.
    Dies,
    /// It runs off the stage.
    Flees,
}

/// The three ways to die, one for each act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Death {
    /// The Mire: the lamp gutters and goes out.
    Flicker,
    /// The Barrow: it falls to pieces.
    Pieces,
    /// The Ashfall: it burns to ash and blows away.
    Ash,
}

/// How long an enemy takes to run off.
pub const FLEE_MS: Ms = 500;

/// How `kind` dies, by the act it belongs to.
pub fn style(kind: EnemyKind) -> Death {
    match enemy_home(kind) {
        Ancient::Lamplighter => Death::Flicker,
        Ancient::Gravewarden => Death::Pieces,
        Ancient::Ashweather => Death::Ash,
    }
}

/// A boss has the longer, more detailed death.
pub fn is_boss(kind: EnemyKind) -> bool {
    enemy_tier(kind) == RoomKind::Boss
}

/// How long `kind` takes to die. Never more than a second and a half.
pub fn duration_ms(kind: EnemyKind) -> Ms {
    match (style(kind), is_boss(kind)) {
        (Death::Flicker, false) => 700,
        (Death::Flicker, true) => 1100,
        (Death::Pieces, false) => 900,
        (Death::Pieces, true) => 1300,
        (Death::Ash, false) => 800,
        (Death::Ash, true) => 1200,
    }
}

/// How far (in columns) a runner has got when it is `p` of the way through running off a
/// stage `room` columns wide: slowly at first, then away.
pub fn flee_shift(p: f32, room: u16) -> u16 {
    let p = p.clamp(0.0, 1.0);
    (p * p * f32::from(room)) as u16
}

/// Whether a runner's feet are off the ground in this beat of its run.
pub fn flee_hop(p: f32) -> bool {
    (p.clamp(0.0, 1.0) * 8.0) as usize % 2 == 1
}

/// The frame of `art` that is `p` of the way through the death of its act.
pub fn frame(art: &[&str], style: Death, boss: bool, p: f32) -> Vec<String> {
    let p = p.clamp(0.0, 1.0);
    let h = art.len();
    let w = art.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let mut grid = vec![vec![' '; w]; h];
    let cells = cells(art);
    match style {
        Death::Flicker => flicker(&cells, boss, p, &mut grid),
        Death::Pieces => pieces(&cells, boss, p, &mut grid),
        Death::Ash => ash(&cells, boss, p, &mut grid),
    }
    grid.into_iter()
        .map(|row| row.into_iter().collect())
        .collect()
}

// ---- helpers --------------------------------------------------------------------------

/// A number in 0..1 that is the same every time for the same cell and seed.
fn hash(x: usize, y: usize, seed: u32) -> f32 {
    let n = (x as u32)
        .wrapping_mul(73_856_093)
        .wrapping_add((y as u32).wrapping_mul(19_349_663))
        .wrapping_add(seed.wrapping_mul(83_492_791))
        .wrapping_mul(2_654_435_761);
    (n % 1000) as f32 / 1000.0
}

/// A cell of art that is not blank.
#[derive(Clone, Copy)]
struct Cell {
    x: usize,
    y: usize,
    c: char,
}

fn cells(art: &[&str]) -> Vec<Cell> {
    let mut out = Vec::new();
    for (y, line) in art.iter().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c != ' ' {
                out.push(Cell { x, y, c });
            }
        }
    }
    out
}

/// A glyph `steps` steps weaker: fill thins out, anything else turns into thin fill.
fn lower(c: char, steps: u32) -> char {
    let mut c = c;
    for _ in 0..steps {
        c = match c {
            '█' => '▓',
            '▓' => '▒',
            '▒' => '░',
            '░' => '·',
            ' ' | '·' => ' ',
            _ => '▒',
        };
    }
    c
}

/// A glyph one step brighter (fill only).
fn raise(c: char) -> char {
    match c {
        '·' => '░',
        '░' => '▒',
        '▒' => '▓',
        '▓' => '█',
        other => other,
    }
}

fn put(grid: &mut [Vec<char>], y: i32, x: i32, c: char) {
    if y < 0 || x < 0 {
        return;
    }
    if let Some(cell) = grid.get_mut(y as usize).and_then(|r| r.get_mut(x as usize)) {
        *cell = c;
    }
}

// ---- the Mire: the lamp gutters ----------------------------------------------------------

// What the picture looks like in each beat: 0 whole, 1 low, 2 lower, 3 out, 4 flaring up, 5 out
// but for a few embers.
const FLICKER: &[u8] = &[0, 1, 0, 2, 1, 2, 3];
const FLICKER_BOSS: &[u8] = &[4, 0, 4, 0, 1, 0, 2, 1, 2, 1, 5, 3];

fn flicker(cells: &[Cell], boss: bool, p: f32, grid: &mut [Vec<char>]) {
    let beats = if boss { FLICKER_BOSS } else { FLICKER };
    let beat = ((p * beats.len() as f32) as usize).min(beats.len() - 1);
    let state = beats[beat];
    for k in cells {
        let (keep, glyph) = match state {
            0 => (true, k.c),
            1 => (hash(k.x, k.y, 5) > 0.25, lower(k.c, 1)),
            2 => (hash(k.x, k.y, 5) > 0.6, lower(k.c, 2)),
            4 => (
                true,
                if hash(k.x, k.y, 7) < 0.05 {
                    '✦'
                } else {
                    raise(k.c)
                },
            ),
            5 => (hash(k.x, k.y, 5) > 0.95, '·'),
            _ => (false, ' '),
        };
        if keep {
            put(grid, k.y as i32, k.x as i32, glyph);
        }
    }
}

// ---- the Barrow: it falls to pieces -----------------------------------------------------

fn pieces(cells: &[Cell], boss: bool, p: f32, grid: &mut [Vec<char>]) {
    let h = grid.len();
    // A boss shakes first, and cracks, before it comes apart.
    let tremor = if boss { 0.2 } else { 0.0 };
    if p < tremor {
        let beat = (p * 40.0) as usize;
        let dx = if beat.is_multiple_of(2) { 1 } else { -1 };
        let cracked = p / tremor * 0.12;
        for k in cells {
            if hash(k.x, k.y, 8) >= cracked {
                put(grid, k.y as i32, k.x as i32 + dx, k.c);
            }
        }
        return;
    }
    let q = (p - tremor) / (1.0 - tremor);
    let (cw, ch) = if boss { (4, 3) } else { (3, 2) };
    let delay_span = if boss { 0.35 } else { 0.45 };
    let fall_span = if boss { 0.45 } else { 0.5 };
    // Rubble first, so that what is still falling is drawn over it.
    for landed_pass in [true, false] {
        for k in cells {
            let (cx, cy) = (k.x / cw, k.y / ch);
            let delay = hash(cx, cy, 2) * delay_span;
            let f = ((q - delay) / fall_span).clamp(0.0, 1.0);
            let landed = f >= 1.0;
            if landed != landed_pass {
                continue;
            }
            let fade = (q - 0.85) / 0.15;
            if q > 0.85 && hash(k.x, k.y, 4) < fade {
                continue;
            }
            let ground = h as i32 - 1;
            let mut y = k.y as i32 + (f * f * (ground - k.y as i32) as f32) as i32;
            let jitter = ((hash(cx, cy, 3) - 0.5) * 2.0 * f * 2.0).round() as i32;
            let glyph = if landed {
                // A boss leaves a deeper pile.
                if boss && hash(k.x, k.y, 9) < 0.4 {
                    y -= 1;
                }
                if hash(k.x, k.y, 6) < 0.5 {
                    '░'
                } else {
                    '▒'
                }
            } else {
                k.c
            };
            put(grid, y, k.x as i32 + jitter, glyph);
        }
    }
    // A boss also throws up dust as the pieces land.
    if boss && q > 0.5 && q < 0.95 {
        let beat = (q * 12.0) as u32;
        for (y, row) in grid.iter_mut().enumerate().skip(h.saturating_sub(3)) {
            for (x, cell) in row.iter_mut().enumerate() {
                if *cell == ' ' && hash(x, y, 20 + beat) < 0.04 {
                    *cell = '·';
                }
            }
        }
    }
}

// ---- the Ashfall: it burns down to ash --------------------------------------------------

fn ash(cells: &[Cell], boss: bool, p: f32, grid: &mut [Vec<char>]) {
    // A boss glows first: a share of its cells flare up as embers.
    let glow = if boss { 0.15 } else { 0.0 };
    if p < glow {
        let share = p / glow * 0.3;
        for k in cells {
            let c = if hash(k.x, k.y, 7) < share {
                '✦'
            } else {
                k.c
            };
            put(grid, k.y as i32, k.x as i32, c);
        }
        return;
    }
    let p = (p - glow) / (1.0 - glow);
    for k in cells {
        let t = hash(k.x, k.y, 1) * 0.6;
        let q = (p - t) / 0.4;
        if q <= 0.0 {
            put(grid, k.y as i32, k.x as i32, k.c);
            continue;
        }
        let stage = (q * 4.0) as u32;
        if stage < 4 {
            let dx = (q * 5.0) as i32;
            let dy = -((q * 2.0) as i32);
            put(
                grid,
                k.y as i32 + dy,
                k.x as i32 + dx,
                lower(k.c, stage + 1),
            );
        } else if boss && p < 0.95 && q < 2.0 && hash(k.x, k.y, 8) < 0.12 {
            // The embers of a boss rise on after the rest has burnt out.
            let rise = ((q - 1.0) * 4.0) as i32;
            let glyph = if hash(k.x, k.y, 11) < 0.33 {
                '✦'
            } else {
                '·'
            };
            put(grid, k.y as i32 - 2 - rise, k.x as i32 + 4 + rise, glyph);
        }
    }
}

#[cfg(test)]
mod tests;
