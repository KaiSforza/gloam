//! The ancient's screen: a big picture of them filling the screen, with the three
//! offers laid over its bottom like cards on a table.

use crate::anim::mix;
use crate::app::{App, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use crate::view::ancient_look::{BG, Pose, drift, look, picture, scramble};
use crate::view::menu::draw_previews;
use crate::widgets::wrap_text;
use gloam_core::ancient::{Ancient, Gain, Tier};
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

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let who = app.session.run.ancient;
    let entries = app.session.entries();
    let cursor = app.cursor.min(entries.len().saturating_sub(1));

    // No frame: the picture and its weather fill the screen.
    let inner = area;

    // Where they are in their idle motions. Nothing moves with animations off.
    if cursor != app.glance.0 {
        app.glance = (cursor, app.clock);
    }
    let pose = Pose {
        clock: app.clock,
        live: app.anim.enabled(),
        glance_ms: app.clock.saturating_sub(app.glance.1),
        plant_ms: app.flourish.map(|(_, t0)| app.clock.saturating_sub(t0)),
    };
    draw_picture(f, inner, who, &pose);

    // The name and what they say.
    f.render_widget(
        Paragraph::new(vec![
            Line::styled(who.name(), bold(theme::ACCENT)),
            Line::styled(
                format!("\"{}\"", who.greeting(app.session.run.character)),
                Style::new().fg(theme::TEXT).add_modifier(Modifier::ITALIC),
            ),
            Line::styled(who.prompt(app.session.run.character), fg(theme::DIM)),
        ])
        .alignment(Alignment::Center),
        Rect::new(inner.x, inner.y, inner.width, BANNER_H),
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
        let boon = app.session.run.offers.get(i);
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
        let desc = boon
            .map(|b| b.description(&app.session.run))
            .unwrap_or_default();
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
        let base = fg(if e.enabled { theme::TEXT } else { theme::DIM });
        let width = inside.width.saturating_sub(2) as usize;
        match boon.map(|b| b.gain) {
            // A relic with a price in its text shows that part in red.
            Some(Gain::Relic(r))
                if r.split_description().1.is_some() && boon.is_some_and(|b| b.cost.is_none()) =>
            {
                lines.extend(crate::widgets::relic_text_lines(r, width, base));
            }
            _ => {
                for l in wrap_text(&desc, width) {
                    lines.push(Line::from(Span::styled(l, base)));
                }
            }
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

/// The ancient's picture in its weather, filling `inner` under the banner rows.
pub fn draw_picture(f: &mut Frame, inner: Rect, who: Ancient, pose: &Pose) {
    let look = look(who);

    // The picture: centred, under the banner, running down behind the offers.
    let art = crate::art::ancient(who);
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

    let cells = picture(who, pose);
    let (dx, dy) = drift(&look, pose);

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
                    .is_some_and(|c| c.is_some());
            // The banner's rows stay clear so the words can be read.
            if in_art || y < inner.y + BANNER_H {
                continue;
            }
            let h = scramble(x as i64 + dx, y as i64 + dy, salt);
            if h % 100 < look.density {
                let ch = look.motes[(h >> 8) as usize % look.motes.len()];
                // Thinner and dimmer towards the top.
                let fade = 0.45 + 0.55 * (y - inner.y) as f32 / inner.height.max(1) as f32;
                let cell = &mut buf[(x, y)];
                cell.set_char(ch);
                cell.set_fg(mix(BG, look.mote_color, fade));
            }
        }
    }

    // The picture, each part in its own colours.
    for (j, row) in cells.iter().enumerate().take(art_rect.height as usize) {
        for (i, cell) in row.iter().enumerate().take(art_rect.width as usize) {
            let Some((ch, color, bold)) = cell else {
                continue;
            };
            let at = &mut buf[(art_rect.x + i as u16, art_rect.y + j as u16)];
            at.set_char(*ch);
            at.set_fg(*color);
            if *bold {
                at.modifier.insert(Modifier::BOLD);
            }
        }
    }
}
