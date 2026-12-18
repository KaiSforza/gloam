//! How each ancient looks and moves: colours for the parts of their picture, eyes
//! that blink, a glow that breathes, wisps that drift, and the staff they plant when
//! you choose. Everything here is a pure function of a [`Pose`], so it can be tested.

use crate::anim::mix;
use gloam_core::ancient::Ancient;
use ratatui::style::Color;
use std::f32::consts::TAU;

pub const BG: Color = Color::Rgb(18, 18, 26);
const HEM: Color = Color::Rgb(40, 40, 54);
const WHITE: Color = Color::Rgb(255, 255, 255);

/// How long the staff takes to come down and back up after a choice, in ms.
pub const PLANT_MS: u64 = 650;
/// How long the eyes stay bright after you look at a different offer, in ms.
const GLANCE_MS: u64 = 500;

/// An inclusive box in the picture's own coordinates: x0, x1, y0, y1.
#[derive(Clone, Copy, Debug)]
pub struct Box4(pub u16, pub u16, pub u16, pub u16);

impl Box4 {
    fn has(self, x: u16, y: u16) -> bool {
        (self.0..=self.1).contains(&x) && (self.2..=self.3).contains(&y)
    }
}

/// A part of the picture with its own colours: `color` for solid cells, `line` for
/// the thin drawn lines (folds, ribs, frames).
pub struct Part {
    pub area: Box4,
    pub color: Color,
    pub line: Color,
}

/// Bits of smoke, steam or sparks that rise through the empty cells of an area.
pub struct Wisps {
    pub area: Box4,
    pub glyphs: &'static [char],
    pub color: Color,
    /// Out of 100 cells.
    pub density: u64,
    /// Milliseconds per row risen.
    pub period_ms: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drift {
    Up,
    Down,
    Sideways,
}

pub struct Look {
    pub body: Color,
    /// Thin drawn lines outside any part.
    pub fold: Color,
    /// Lamps, lanterns and fires.
    pub glow: Color,
    pub eye: Color,
    /// What an eyelid looks like.
    pub lid: Color,
    pub parts: &'static [Part],
    pub eyes: &'static [Box4],
    /// What moves when they plant their staff.
    pub staff: Box4,
    pub wisps: &'static [Wisps],
    /// The weather across the whole screen.
    pub motes: &'static [char],
    pub density: u64,
    pub mote_color: Color,
    pub drift: Drift,
    pub drift_ms: u64,
    /// One full breath of the glow, in ms.
    pub breath_ms: u64,
    /// 0 is the whole glow breathing as one, higher flickers cell by cell.
    pub flicker: f32,
    pub blink_every: u64,
    pub blink_at: u64,
}

pub fn look(who: Ancient) -> Look {
    match who {
        Ancient::Lamplighter => Look {
            body: Color::Rgb(214, 170, 104),
            fold: Color::Rgb(120, 78, 52),
            glow: Color::Rgb(255, 190, 90),
            eye: Color::Rgb(255, 240, 170),
            lid: Color::Rgb(150, 100, 64),
            parts: &[
                // The hood, warm and pale.
                Part {
                    area: Box4(34, 70, 3, 13),
                    color: Color::Rgb(238, 204, 130),
                    line: Color::Rgb(180, 130, 80),
                },
                // The robe, deep amber with darker folds.
                Part {
                    area: Box4(20, 76, 13, 29),
                    color: Color::Rgb(196, 122, 70),
                    line: Color::Rgb(118, 66, 48),
                },
                // The pole, old wood.
                Part {
                    area: Box4(76, 80, 9, 29),
                    color: Color::Rgb(150, 104, 64),
                    line: Color::Rgb(150, 104, 64),
                },
                // The lantern itself.
                Part {
                    area: Box4(66, 92, 0, 8),
                    color: Color::Rgb(255, 214, 120),
                    line: Color::Rgb(255, 214, 120),
                },
                // Lamp posts, cold iron.
                Part {
                    area: Box4(4, 16, 10, 29),
                    color: Color::Rgb(112, 124, 150),
                    line: Color::Rgb(112, 124, 150),
                },
                Part {
                    area: Box4(98, 114, 13, 29),
                    color: Color::Rgb(112, 124, 150),
                    line: Color::Rgb(112, 124, 150),
                },
            ],
            eyes: &[Box4(42, 46, 8, 9), Box4(53, 57, 8, 9)],
            staff: Box4(66, 92, 0, 8),
            wisps: &[Wisps {
                area: Box4(58, 100, 0, 8),
                glyphs: &['·', '∙', '˙', '*'],
                color: Color::Rgb(255, 190, 90),
                density: 9,
                period_ms: 210,
            }],
            motes: &['·', '∙', '·', '░'],
            density: 5,
            mote_color: Color::Rgb(150, 112, 60),
            drift: Drift::Up,
            drift_ms: 260,
            breath_ms: 1400,
            flicker: 1.6,
            blink_every: 3700,
            blink_at: 400,
        },
        Ancient::Gravewarden => Look {
            body: Color::Rgb(150, 172, 200),
            fold: Color::Rgb(214, 206, 180),
            glow: Color::Rgb(120, 255, 190),
            eye: Color::Rgb(150, 255, 210),
            lid: Color::Rgb(70, 86, 108),
            parts: &[
                // The cloak, dusk violet.
                Part {
                    area: Box4(20, 96, 14, 29),
                    color: Color::Rgb(112, 92, 160),
                    line: Color::Rgb(76, 64, 120),
                },
                // The armour, steel with bone ribs.
                Part {
                    area: Box4(40, 78, 14, 29),
                    color: Color::Rgb(104, 132, 176),
                    line: Color::Rgb(214, 206, 180),
                },
                Part {
                    area: Box4(34, 82, 10, 13),
                    color: Color::Rgb(104, 132, 176),
                    line: Color::Rgb(214, 206, 180),
                },
                // The helm and horns, bone.
                Part {
                    area: Box4(40, 78, 0, 10),
                    color: Color::Rgb(196, 200, 214),
                    line: Color::Rgb(214, 206, 180),
                },
                // The halberd's blade, bright silver.
                Part {
                    area: Box4(76, 84, 0, 6),
                    color: Color::Rgb(232, 238, 250),
                    line: Color::Rgb(232, 238, 250),
                },
                // Fences, rust.
                Part {
                    area: Box4(0, 19, 19, 25),
                    color: Color::Rgb(150, 100, 80),
                    line: Color::Rgb(150, 100, 80),
                },
                Part {
                    area: Box4(98, 115, 19, 25),
                    color: Color::Rgb(150, 100, 80),
                    line: Color::Rgb(150, 100, 80),
                },
                // Gravestones, damp stone.
                Part {
                    area: Box4(6, 27, 25, 29),
                    color: Color::Rgb(128, 148, 140),
                    line: Color::Rgb(160, 180, 170),
                },
                Part {
                    area: Box4(98, 112, 25, 29),
                    color: Color::Rgb(128, 148, 140),
                    line: Color::Rgb(160, 180, 170),
                },
            ],
            eyes: &[Box4(50, 54, 4, 8), Box4(61, 65, 4, 8)],
            staff: Box4(76, 84, 0, 6),
            wisps: &[
                Wisps {
                    area: Box4(0, 22, 6, 18),
                    glyphs: &['·', '˚', '°'],
                    color: Color::Rgb(120, 255, 190),
                    density: 6,
                    period_ms: 330,
                },
                Wisps {
                    area: Box4(94, 115, 6, 18),
                    glyphs: &['·', '˚', '°'],
                    color: Color::Rgb(120, 255, 190),
                    density: 6,
                    period_ms: 390,
                },
            ],
            motes: &['░', '░', '·', '▒'],
            density: 6,
            mote_color: Color::Rgb(70, 86, 108),
            drift: Drift::Sideways,
            drift_ms: 420,
            breath_ms: 2600,
            flicker: 0.12,
            blink_every: 5200,
            blink_at: 1700,
        },
        Ancient::Ashweather => Look {
            body: Color::Rgb(186, 164, 158),
            fold: Color::Rgb(206, 178, 214),
            glow: Color::Rgb(255, 150, 70),
            eye: Color::Rgb(255, 205, 110),
            lid: Color::Rgb(130, 96, 140),
            parts: &[
                // The hood and its spectacle frames.
                Part {
                    area: Box4(34, 62, 2, 11),
                    color: Color::Rgb(172, 142, 202),
                    line: Color::Rgb(226, 186, 104),
                },
                // The shawl, plum with pale lace.
                Part {
                    area: Box4(20, 66, 11, 29),
                    color: Color::Rgb(140, 98, 152),
                    line: Color::Rgb(206, 178, 214),
                },
                // The cane, bone.
                Part {
                    area: Box4(26, 32, 13, 29),
                    color: Color::Rgb(238, 224, 192),
                    line: Color::Rgb(238, 224, 192),
                },
                // The cauldron, iron, with a green brew.
                Part {
                    area: Box4(64, 86, 17, 24),
                    color: Color::Rgb(96, 102, 118),
                    line: Color::Rgb(96, 102, 118),
                },
                Part {
                    area: Box4(66, 84, 17, 18),
                    color: Color::Rgb(150, 220, 110),
                    line: Color::Rgb(150, 220, 110),
                },
                // The hut, grey timber.
                Part {
                    area: Box4(0, 22, 19, 26),
                    color: Color::Rgb(156, 116, 84),
                    line: Color::Rgb(112, 84, 62),
                },
                // The dead tree.
                Part {
                    area: Box4(98, 112, 10, 29),
                    color: Color::Rgb(112, 100, 94),
                    line: Color::Rgb(112, 100, 94),
                },
            ],
            eyes: &[Box4(41, 43, 6, 7), Box4(52, 54, 6, 7)],
            staff: Box4(26, 32, 13, 18),
            wisps: &[
                // Steam off the cauldron.
                Wisps {
                    area: Box4(64, 88, 8, 16),
                    glyphs: &['°', 'o', '·', '˚'],
                    color: Color::Rgb(170, 210, 150),
                    density: 10,
                    period_ms: 240,
                },
                // Smoke from the hut.
                Wisps {
                    area: Box4(0, 22, 8, 18),
                    glyphs: &['·', '∙', '░'],
                    color: Color::Rgb(130, 118, 120),
                    density: 6,
                    period_ms: 360,
                },
            ],
            motes: &['.', '·', ',', '˙'],
            density: 7,
            mote_color: Color::Rgb(112, 98, 96),
            drift: Drift::Down,
            drift_ms: 230,
            breath_ms: 1700,
            flicker: 0.7,
            blink_every: 4400,
            blink_at: 900,
        },
    }
}

/// A cheap, fixed scramble of a cell: the same cell is always the same.
pub fn scramble(x: i64, y: i64, salt: u64) -> u64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B1) ^ (y as u64).wrapping_mul(0x85EB_CA6B) ^ salt;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// What moment the picture is drawn at.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub clock: u64,
    /// False draws a still picture (animations off).
    pub live: bool,
    /// Milliseconds since the cursor last moved to another offer.
    pub glance_ms: u64,
    /// Milliseconds since a choice was made, while the staff is coming down.
    pub plant_ms: Option<u64>,
}

impl Pose {
    /// How bright the strike of the staff is, 0 to 1.
    fn flare(&self) -> f32 {
        let Some(p) = self.plant_ms.filter(|_| self.live) else {
            return 0.0;
        };
        let p = p as f32;
        if p < 120.0 {
            p / 120.0 * 0.3
        } else {
            (1.0 - (p - 120.0) / (PLANT_MS as f32 - 120.0)).clamp(0.0, 1.0)
        }
    }

    /// How much the eyes are lit from being looked at, 0 to 1.
    fn glance(&self) -> f32 {
        if self.live && self.glance_ms < GLANCE_MS {
            1.0 - self.glance_ms as f32 / GLANCE_MS as f32
        } else {
            0.0
        }
    }

    /// 0 open, 1 half shut, 2 shut.
    fn lids(&self, look: &Look) -> u8 {
        if !self.live {
            return 0;
        }
        if let Some(p) = self.plant_ms {
            // Squinting with the effort.
            return if p < 380 { 2 } else { 0 };
        }
        match (self.clock + look.blink_at) % look.blink_every {
            0..90 => 1,
            90..220 => 2,
            220..310 => 1,
            _ => 0,
        }
    }
}

/// How far down the staff is, in rows, this long after the choice.
pub fn plant_rows(since_ms: u64) -> usize {
    match since_ms {
        0..120 => 1,
        120..380 => 2,
        380..520 => 1,
        _ => 0,
    }
}

/// How far the weather has drifted, as an offset to sample the scramble at.
pub fn drift(look: &Look, pose: &Pose) -> (i64, i64) {
    if !pose.live {
        return (0, 0);
    }
    let k = (pose.clock / look.drift_ms) as i64;
    match look.drift {
        Drift::Up => (0, k),
        Drift::Down => (0, -k),
        Drift::Sideways => (-k, 0),
    }
}

/// A cell of the finished picture: the glyph, its colour and whether it is bold.
pub type Cell = Option<(char, Color, bool)>;

fn is_line(c: char) -> bool {
    matches!(
        c,
        '│' | '╱'
            | '╲'
            | '═'
            | '║'
            | '╞'
            | '╪'
            | '╡'
            | '┃'
            | '╭'
            | '╮'
            | '╰'
            | '╯'
            | '─'
            | '▲'
            | '▼'
            | '╋'
    )
}

fn paint(look: &Look, pose: &Pose, x: u16, y: u16, c: char, rows: usize) -> (char, Color, bool) {
    let flare = pose.flare();
    if c == '◉' {
        let in_eye = look.eyes.iter().any(|b| b.has(x, y));
        let base = if in_eye { look.eye } else { look.glow };
        let wave = if pose.live {
            let phase = (x as f32 * 0.9 + y as f32 * 1.7) * look.flicker;
            0.5 + 0.5 * (pose.clock as f32 / look.breath_ms as f32 * TAU + phase).sin()
        } else {
            1.0
        };
        let mut col = mix(mix(base, BG, 0.3), mix(base, WHITE, 0.3), wave);
        let lift = if in_eye { pose.glance() * 0.5 } else { 0.0 };
        col = mix(col, WHITE, (flare * 0.7).max(lift));
        return (c, col, true);
    }
    let part = look.parts.iter().rev().find(|p| p.area.has(x, y));
    let line = is_line(c);
    let base = match part {
        Some(p) if line => p.line,
        Some(p) => p.color,
        None if line => look.fold,
        None => look.body,
    };
    let shade = match c {
        '░' => 0.5,
        '▒' => 0.28,
        '▓' => 0.12,
        _ => 0.0,
    };
    let t = y as f32 / rows.max(1) as f32;
    let mut col = mix(mix(base, BG, shade), HEM, t * t * 0.55);
    if look.staff.has(x, y) {
        col = mix(col, WHITE, flare * 0.5);
    }
    (c, col, false)
}

/// The picture at this moment, one [`Cell`] per column and row of the art.
pub fn picture(who: Ancient, pose: &Pose) -> Vec<Vec<Cell>> {
    let look = look(who);
    let art = who.art();
    let rows = art.len();
    let width = art.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let mut grid: Vec<Vec<Cell>> = vec![vec![None; width]; rows];
    for (y, line) in art.iter().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c != ' ' {
                grid[y][x] = Some(paint(&look, pose, x as u16, y as u16, c, rows));
            }
        }
    }
    plant(&look, pose, &mut grid);
    blink(&look, pose, &mut grid);
    wisps(&look, pose, who, &mut grid);
    grid
}

/// Bring the staff's head down and back up.
fn plant(look: &Look, pose: &Pose, grid: &mut [Vec<Cell>]) {
    let dy = pose
        .plant_ms
        .filter(|_| pose.live)
        .map(plant_rows)
        .unwrap_or(0);
    if dy == 0 {
        return;
    }
    let b = look.staff;
    let mut moved = Vec::new();
    for y in b.2 as usize..=(b.3 as usize).min(grid.len().saturating_sub(1)) {
        for x in b.0 as usize..=(b.1 as usize).min(grid[y].len().saturating_sub(1)) {
            moved.push((x, y, grid[y][x].take()));
        }
    }
    for (x, y, cell) in moved {
        if let Some(c) = cell
            && let Some(row) = grid.get_mut(y + dy)
        {
            row[x] = Some(c);
        }
    }
}

/// Shut the eyes for a blink.
fn blink(look: &Look, pose: &Pose, grid: &mut [Vec<Cell>]) {
    let state = pose.lids(look);
    if state == 0 {
        return;
    }
    let is_eye = |cell: &Cell| matches!(cell, Some(('◉', _, _)));
    for b in look.eyes {
        let rows: Vec<usize> = (b.2..=b.3)
            .map(|y| y as usize)
            .filter(|&y| {
                grid.get(y)
                    .is_some_and(|r| (b.0..=b.1).any(|x| r.get(x as usize).is_some_and(is_eye)))
            })
            .collect();
        let (Some(&top), Some(&bottom)) = (rows.first(), rows.last()) else {
            continue;
        };
        let mid = (top + bottom) / 2;
        for &y in &rows {
            for x in b.0..=b.1 {
                let Some(cell) = grid[y].get_mut(x as usize) else {
                    continue;
                };
                if !is_eye(cell) {
                    continue;
                }
                let shut = if state == 1 {
                    y == top || (bottom - top >= 3 && y == bottom)
                } else {
                    true
                };
                if !shut {
                    continue;
                }
                *cell = if state == 2 && y == mid {
                    Some(('─', mix(look.eye, BG, 0.4), true))
                } else {
                    Some(('▒', look.lid, false))
                };
            }
        }
    }
}

/// Smoke, steam and sparks rising through the empty cells.
fn wisps(look: &Look, pose: &Pose, who: Ancient, grid: &mut [Vec<Cell>]) {
    if !pose.live {
        return;
    }
    let burst = (pose.flare() * 30.0) as u64;
    for w in look.wisps {
        let k = (pose.clock / w.period_ms) as i64;
        for y in w.area.2..=w.area.3 {
            for x in w.area.0..=w.area.1 {
                let Some(cell) = grid
                    .get_mut(y as usize)
                    .and_then(|r| r.get_mut(x as usize))
                    .filter(|c| c.is_none())
                else {
                    continue;
                };
                let h = scramble(x as i64, y as i64 + k, who as u64 * 31 + w.area.0 as u64);
                if h % 100 < w.density + burst {
                    let glyph = w.glyphs[(h >> 8) as usize % w.glyphs.len()];
                    let strength = 0.45 + 0.55 * ((h >> 20) % 100) as f32 / 100.0;
                    *cell = Some((glyph, mix(BG, w.color, strength), false));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(clock: u64) -> Pose {
        Pose {
            clock,
            live: true,
            ..Pose::default()
        }
    }

    fn text(grid: &[Vec<Cell>]) -> Vec<String> {
        grid.iter()
            .map(|r| r.iter().map(|c| c.map_or(' ', |c| c.0)).collect())
            .collect()
    }

    #[test]
    fn a_still_picture_is_the_art() {
        for who in Ancient::ALL {
            let grid = picture(who, &Pose::default());
            for (got, want) in text(&grid).iter().zip(who.art()) {
                assert_eq!(got.trim_end(), want.trim_end(), "{who:?}");
            }
        }
    }

    #[test]
    fn every_box_lies_on_the_picture() {
        for who in Ancient::ALL {
            let look = look(who);
            let art: Vec<Vec<char>> = who.art().iter().map(|l| l.chars().collect()).collect();
            let at = |x: u16, y: u16| art[y as usize].get(x as usize).copied().unwrap_or(' ');
            for p in look.parts {
                assert!(p.area.1 < 116 && p.area.3 < 30, "{who:?}");
                assert!(p.area.0 <= p.area.1 && p.area.2 <= p.area.3, "{who:?}");
            }
            for e in look.eyes {
                let glows = (e.2..=e.3)
                    .flat_map(|y| (e.0..=e.1).map(move |x| (x, y)))
                    .filter(|&(x, y)| at(x, y) == '◉')
                    .count();
                assert!(glows >= 6, "{who:?}: an eye box holds {glows} glows");
            }
            let s = look.staff;
            let filled = (s.2..=s.3)
                .flat_map(|y| (s.0..=s.1).map(move |x| (x, y)))
                .filter(|&(x, y)| at(x, y) != ' ')
                .count();
            assert!(filled >= 10, "{who:?}: the staff box holds {filled} cells");
        }
    }

    #[test]
    fn eyes_blink_now_and_then_and_are_open_the_rest_of_the_time() {
        for who in Ancient::ALL {
            let look = look(who);
            let glows = |clock: u64| {
                picture(who, &pose(clock))
                    .iter()
                    .flatten()
                    .filter(|c| matches!(c, Some(('◉', _, _))))
                    .count()
            };
            // Mid-blink, in the middle of the cycle's shut stretch.
            let shut = glows(look.blink_every * 2 - look.blink_at + 150);
            let open = glows(look.blink_every * 2 - look.blink_at + 1000);
            assert!(shut + 6 <= open, "{who:?}: {shut} glows shut, {open} open");
        }
    }

    #[test]
    fn the_staff_comes_down_and_goes_back() {
        for who in Ancient::ALL {
            let at = |ms: Option<u64>| {
                text(&picture(
                    who,
                    &Pose {
                        clock: 1,
                        live: true,
                        plant_ms: ms,
                        ..Pose::default()
                    },
                ))
            };
            let before = at(None);
            let down = at(Some(200));
            let after = at(Some(PLANT_MS));
            assert_ne!(before, down, "{who:?} did not move");
            assert_eq!(before.len(), down.len());
            assert_eq!(plant_rows(PLANT_MS), 0);
            // Compare only the staff's own rows: the wisps differ with the burst.
            let s = look(who).staff;
            for y in s.2 as usize..=s.3 as usize {
                assert_eq!(
                    before[y].chars().take(s.1 as usize + 1).collect::<String>(),
                    after[y].chars().take(s.1 as usize + 1).collect::<String>(),
                    "{who:?} row {y} did not come back"
                );
            }
        }
    }

    #[test]
    fn the_parts_wear_different_colours() {
        for who in Ancient::ALL {
            let mut colours = std::collections::HashSet::new();
            for c in picture(who, &Pose::default()).iter().flatten().flatten() {
                colours.insert(format!("{:?}", c.1));
            }
            assert!(
                colours.len() >= 15,
                "{who:?}: only {} colours",
                colours.len()
            );
        }
    }

    #[test]
    fn the_glow_breathes() {
        let who = Ancient::Gravewarden;
        let colour = |clock: u64| {
            picture(who, &pose(clock))
                .iter()
                .flatten()
                .flatten()
                .find(|c| c.0 == '◉')
                .map(|c| c.1)
        };
        let seen: std::collections::HashSet<String> =
            (0..26).map(|i| format!("{:?}", colour(i * 100))).collect();
        assert!(seen.len() > 5, "{seen:?}");
    }
}
