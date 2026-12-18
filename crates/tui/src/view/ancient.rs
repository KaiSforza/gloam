//! The ancient's screen: a big picture of them filling the screen, with the three
//! offers laid over its bottom like cards on a table.

use crate::anim::mix;
use crate::app::{App, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use crate::view::menu::draw_previews;
use crate::widgets::{art_lines, wrap_text};
use gloam_core::ancient::{Ancient, Tier};
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

const TILE_W: u16 = 46;
const TILE_H: u16 = 7;
const GAP: u16 = 2;
/// Rows above the picture for the name and the greeting.
const BANNER_H: u16 = 3;

/// Colours and the weather of each ancient's corner of the Mire.
struct Look {
    body: Color,
    glow: Color,
    /// What drifts about the screen, and how often (out of 100 cells).
    motes: &'static [char],
    density: u64,
    mote_color: Color,
}

fn look(who: Ancient) -> Look {
    match who {
        Ancient::Lamplighter => Look {
            body: Color::Rgb(214, 170, 104),
            glow: Color::Rgb(255, 232, 130),
            motes: &['·', '∙', '·', '░'],
            density: 5,
            mote_color: Color::Rgb(150, 112, 60),
        },
        Ancient::Gravewarden => Look {
            body: Color::Rgb(150, 172, 200),
            glow: Color::Rgb(120, 255, 190),
            motes: &['░', '░', '·', '▒'],
            density: 6,
            mote_color: Color::Rgb(70, 86, 108),
        },
        Ancient::Ashweather => Look {
            body: Color::Rgb(186, 164, 158),
            glow: Color::Rgb(255, 150, 70),
            motes: &['.', '·', ',', '˙'],
            density: 7,
            mote_color: Color::Rgb(112, 98, 96),
        },
    }
}

/// A cheap, fixed scramble of a cell: the same cell is always the same.
fn scramble(x: u16, y: u16, salt: u64) -> u64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B1) ^ (y as u64).wrapping_mul(0x85EB_CA6B) ^ salt;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let who = app.run.ancient;
    let look = look(who);
    let entries = app.entries();
    let cursor = app.cursor.min(entries.len().saturating_sub(1));

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT))
        .title(Line::styled(format!(" {} ", who.name()), bold(theme::TEXT)));
    let inner = block.inner(area);
    f.render_widget(block, area);

    // The picture: centred, under the banner, running down behind the offers.
    let art = who.art();
    let art_w = art
        .iter()
        .map(|l| l.chars().count() as u16)
        .max()
        .unwrap_or(0);
    let art_rect = Rect::new(
        inner.x + inner.width.saturating_sub(art_w) / 2,
        inner.y + BANNER_H,
        art_w.min(inner.width),
        (art.len() as u16).min(inner.height.saturating_sub(BANNER_H)),
    );

    let cells: Vec<Vec<char>> = art.iter().map(|l| l.chars().collect()).collect();
    // Weather first, so the picture and the offers sit in it.
    let salt = who as u64 * 7919 + 13;
    let buf = f.buffer_mut();
    for y in inner.y..inner.bottom() {
        for x in inner.x..inner.right() {
            // Only where the picture has something to show: weather drifts through
            // the gaps in it.
            let in_art = x >= art_rect.x
                && x < art_rect.right()
                && y >= art_rect.y
                && y < art_rect.bottom()
                && cells[(y - art_rect.y) as usize]
                    .get((x - art_rect.x) as usize)
                    .is_some_and(|c| *c != ' ');
            // The banner's rows stay clear so the words can be read.
            if in_art || y < inner.y + BANNER_H {
                continue;
            }
            let h = scramble(x, y, salt);
            if h % 100 < look.density {
                let ch = look.motes[(h >> 8) as usize % look.motes.len()];
                // Thinner and dimmer towards the top.
                let fade = 0.45 + 0.55 * (y - inner.y) as f32 / inner.height.max(1) as f32;
                let cell = &mut buf[(x, y)];
                cell.set_char(ch);
                cell.set_fg(mix(Color::Rgb(18, 18, 26), look.mote_color, fade));
            }
        }
    }

    // The picture, fading into the dark towards its hem.
    for (i, line) in art.iter().enumerate().take(art_rect.height as usize) {
        let t = i as f32 / art.len().max(1) as f32;
        let body = mix(look.body, Color::Rgb(40, 40, 54), t * t * 0.55);
        let row = Rect::new(art_rect.x, art_rect.y + i as u16, art_rect.width, 1);
        f.render_widget(Paragraph::new(art_lines(&[line], body, look.glow)), row);
    }

    // The name and what they say.
    f.render_widget(
        Paragraph::new(vec![
            Line::styled(
                format!("\"{}\"", who.greeting()),
                Style::new().fg(theme::TEXT).add_modifier(Modifier::ITALIC),
            ),
            Line::styled(
                "Choose one. A gift is free; a bargain is worth more, but costs you.",
                fg(theme::DIM),
            ),
        ])
        .alignment(Alignment::Center),
        Rect::new(inner.x, inner.y + 1, inner.width, 2),
    );

    // The offers, side by side over the bottom of the picture.
    let n = entries.len() as u16;
    let total = n * TILE_W + n.saturating_sub(1) * GAP;
    let x0 = inner.x + inner.width.saturating_sub(total) / 2;
    let y = inner.bottom().saturating_sub(TILE_H);
    let mut looked_at: Option<Rect> = None;
    for (i, e) in entries.iter().enumerate() {
        let tile = Rect::new(x0 + i as u16 * (TILE_W + GAP), y, TILE_W, TILE_H);
        let selected = i == cursor;
        let boon = app.run.offers.get(i);
        let (tag, tag_color) = match boon.map(|b| b.tier()) {
            Some(Tier::Bargain) => (" Bargain ", theme::GOLD),
            _ => (" Gift ", theme::GOOD),
        };
        let border = if selected {
            bold(theme::SELECT)
        } else {
            fg(tag_color)
        };
        let block = Block::bordered()
            .border_type(if selected {
                BorderType::Thick
            } else {
                BorderType::Rounded
            })
            .border_style(border)
            .title(Line::styled(tag, bold(tag_color)));
        let inside = block.inner(tile);
        f.render_widget(Clear, tile);
        f.render_widget(block, tile);
        let name = boon.map(|b| b.name()).unwrap_or_default();
        let desc = boon.map(|b| b.description(&app.run)).unwrap_or_default();
        let mut lines = vec![
            Line::styled(
                name,
                if selected {
                    Style::new()
                        .fg(Color::Black)
                        .bg(theme::SELECT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    bold(tag_color)
                },
            ),
            Line::raw(""),
        ];
        for l in wrap_text(&desc, inside.width.saturating_sub(2) as usize) {
            lines.push(Line::from(Span::styled(
                l,
                fg(if e.enabled { theme::TEXT } else { theme::DIM }),
            )));
        }
        f.render_widget(
            Paragraph::new(lines),
            Rect::new(
                inside.x + 1,
                inside.y,
                inside.width.saturating_sub(2),
                inside.height,
            ),
        );
        app.hits.push(HitRegion {
            rect: tile,
            hit: Hit::Choice(i),
        });
        if selected {
            looked_at = Some(tile);
        }
    }
    if let (Some(tile), Some(p)) = (
        looked_at,
        entries.get(cursor).map(|e| e.previews.as_slice()),
    ) && !p.is_empty()
        && app.tip_ready(cursor)
    {
        draw_previews(f, tile, p);
    }
}
