//! The act map, drawn bottom (floor 1) to top (boss).

use crate::app::{App, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use gloam_core::map::{Map, NodeId, NodeKind, FLOORS, WIDTH};
use gloam_core::run::Run;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph, Wrap};
use ratatui::Frame;

const COL_STEP: u16 = 8;
const MAP_W: u16 = (WIDTH as u16 - 1) * COL_STEP + 3 + 8;

pub fn kind_glyph(kind: NodeKind) -> char {
    match kind {
        NodeKind::Fight => 'F',
        NodeKind::Elite => 'E',
        NodeKind::Rest => 'R',
        NodeKind::Shop => '$',
        NodeKind::Boss => 'B',
    }
}

pub fn kind_color(kind: NodeKind) -> Color {
    match kind {
        NodeKind::Fight => theme::TEXT,
        NodeKind::Elite => theme::BAD,
        NodeKind::Rest => theme::GOOD,
        NodeKind::Shop => theme::GOLD,
        NodeKind::Boss => theme::POWER,
    }
}

fn kind_blurb(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Fight => "A fight against a group of enemies. Rewards: gold and a card.",
        NodeKind::Elite => "A dangerous fight. Rewards: gold, a card and a relic.",
        NodeKind::Rest => "A quiet place. Heal, or remove a card from your deck.",
        NodeKind::Shop => "Spend gold on cards, relics and card removal.",
        NodeKind::Boss => "The guardian of this act.",
    }
}

/// Screen position of a node's token (3 cells wide).
fn node_pos(map: &Map, id: NodeId, origin: Rect) -> (u16, u16) {
    let n = map.node(id);
    let x = origin.x + 4 + n.col as u16 * COL_STEP;
    let y = origin.y + ((FLOORS - n.floor) as u16) * 2;
    (x, y)
}

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let [map_area, side] =
        Layout::horizontal([Constraint::Length(MAP_W + 2), Constraint::Min(0)]).areas(area);
    draw_map(f, map_area, app);
    draw_side(f, side, app);
}

fn draw_map(f: &mut Frame, area: Rect, app: &mut App) {
    let run: &Run = &app.run;
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::DIM))
        .title(Line::styled(
            format!(" Act {} ", run.act),
            bold(theme::TEXT),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let map = &run.map;
    let available = run.available_nodes();
    let cursor_node = available.get(app.cursor).copied();
    let origin = Rect::new(inner.x, inner.y, inner.width, inner.height);

    // Edges first, so nodes draw over them.
    for (id, node) in map.nodes.iter().enumerate() {
        let (x, y) = node_pos(map, id, origin);
        for &next in &node.next {
            let (nx, _) = node_pos(map, next, origin);
            let (ch, cx) = if nx == x {
                ('|', x + 1)
            } else if nx > x {
                ('/', x + 1 + (nx - x).min(COL_STEP) / 2)
            } else {
                ('\\', (x + 1).saturating_sub((x - nx).min(COL_STEP) / 2))
            };
            let on_route = run.position == Some(id) || (run.position.is_none() && false);
            let walked = run.visited.contains(&id) && run.visited.contains(&next);
            let style = if walked {
                bold(theme::ACCENT)
            } else if on_route {
                fg(theme::TEXT)
            } else {
                fg(Color::Rgb(70, 70, 88))
            };
            if y >= 1 && y - 1 < inner.bottom() && cx < inner.right() {
                f.buffer_mut().set_string(cx, y - 1, ch.to_string(), style);
            }
        }
    }

    for (id, node) in map.nodes.iter().enumerate() {
        let (x, y) = node_pos(map, id, origin);
        if y >= inner.bottom() || x + 3 > inner.right() {
            continue;
        }
        let glyph = kind_glyph(node.kind);
        let visited = run.visited.contains(&id);
        let is_avail = available.contains(&id);
        let is_cursor = cursor_node == Some(id);
        let here = run.position == Some(id);
        let (open, close) = if visited { ('(', ')') } else { ('[', ']') };
        let text = format!("{open}{glyph}{close}");
        let mut style = if visited {
            fg(theme::DIM)
        } else if is_avail {
            bold(kind_color(node.kind))
        } else {
            fg(kind_color(node.kind)).add_modifier(Modifier::DIM)
        };
        if here {
            style = bold(theme::SELECT);
        }
        if is_cursor {
            style = Style::new()
                .fg(Color::Black)
                .bg(theme::SELECT)
                .add_modifier(Modifier::BOLD);
        }
        f.buffer_mut().set_string(x, y, text, style);
        if is_avail {
            if let Some(i) = available.iter().position(|&a| a == id) {
                app.hits.push(HitRegion {
                    rect: Rect::new(x.saturating_sub(1), y, 5, 1),
                    hit: Hit::Node(i),
                });
            }
        }
    }
}

fn draw_side(f: &mut Frame, area: Rect, app: &App) {
    let run = &app.run;
    let available = run.available_nodes();
    let mut lines: Vec<Line<'static>> = vec![
        Line::styled("Choose your path", bold(theme::TEXT)),
        Line::raw(""),
    ];
    if let Some(&id) = available.get(app.cursor) {
        let node = run.map.node(id);
        lines.push(Line::from(vec![
            Span::styled(
                format!("[{}] ", kind_glyph(node.kind)),
                bold(kind_color(node.kind)),
            ),
            Span::styled(
                format!("{}  (floor {})", node.kind.name(), node.floor + 1),
                bold(theme::TEXT),
            ),
        ]));
        lines.push(Line::styled(kind_blurb(node.kind), fg(theme::DIM)));
    } else {
        lines.push(Line::styled("The path is closed.", fg(theme::DIM)));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        "←/→ choose   Enter go   d deck   q quit",
        fg(theme::DIM),
    ));
    lines.push(Line::raw(""));
    lines.push(Line::styled("Legend", bold(theme::TEXT)));
    for kind in [
        NodeKind::Fight,
        NodeKind::Elite,
        NodeKind::Rest,
        NodeKind::Shop,
        NodeKind::Boss,
    ] {
        lines.push(Line::from(vec![
            Span::styled(format!("[{}] ", kind_glyph(kind)), bold(kind_color(kind))),
            Span::styled(kind.name().to_string(), fg(theme::TEXT)),
        ]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled("Relics", bold(theme::TEXT)));
    for r in &run.relics {
        lines.push(Line::from(vec![
            Span::styled(format!("{}: ", r.name()), bold(theme::ACCENT)),
            Span::styled(r.description().to_string(), fg(theme::DIM)),
        ]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        format!("Deck: {} cards", run.deck.len()),
        fg(theme::TEXT),
    ));

    let r = Rect::new(
        area.x + 2,
        area.y + 1,
        area.width.saturating_sub(4).min(80),
        area.height,
    );
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), r);
}
