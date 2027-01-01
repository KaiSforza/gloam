//! The act map, drawn bottom (floor 1) to top (boss).
//!
//! Paths are drawn with box-drawing characters. Each connector row is built
//! as a grid of "which sides does a line leave this cell on" bitmasks, so
//! lines that share a cell merge into the right junction (`┬ ┴ ├ ┤ ┼`).

use crate::app::{App, Hit, HitRegion};
use crate::art::ICON_W;
use crate::theme::{self, bold, fg};
use gloam_core::map::{Map, NodeId, NodeKind, WIDTH};
use gloam_core::run::{Room, Run};
use gloam_middle::text::screens::map as screens;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Clear, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap,
};
use std::collections::BTreeMap;

// The map is laid out in content coordinates: (0, 0) is the top left of the frame's inside
// before it is scrolled. Rooms are far enough apart for a finger: every room has a box of
// 7x3 cells around its token (the boss: its icon and a cell either side), the box is what
// lights up and what is clicked, and no two boxes ever meet.

/// Cells between the columns of rooms.
pub(crate) const COL_STEP: u16 = 10;
/// Rows between the floors: the token and three rows of path.
pub(crate) const FLOOR_ROWS: u16 = 4;
/// A row above the boss, for its box.
pub(crate) const TOP_PAD: u16 = 1;
pub(crate) const MAP_W: u16 = (WIDTH as u16 - 1) * COL_STEP + 3 + 8;
/// A room's box: its three-cell token, two cells either side and a row above and below.
const BOX_W: u16 = 7;
const BOX_H: u16 = 3;

/// Rows of map inside the frame: a pad, the boss, four rows a floor, a connector and the
/// ancient's emblem. `floors` is the map's [`Map::floor_count`].
pub(crate) fn content_rows(floors: usize) -> u16 {
    TOP_PAD + floors as u16 * FLOOR_ROWS + 2 + super::emblem::H
}

pub const UP: u8 = 1;
pub const DOWN: u8 = 2;
pub const LEFT: u8 = 4;
pub const RIGHT: u8 = 8;

/// The box-drawing character for a cell with lines leaving on these sides.
pub fn box_char(mask: u8) -> char {
    match mask {
        m if m == UP | DOWN => '│',
        m if m == LEFT | RIGHT => '─',
        m if m == DOWN | RIGHT => '┌',
        m if m == DOWN | LEFT => '┐',
        m if m == UP | RIGHT => '└',
        m if m == UP | LEFT => '┘',
        m if m == UP | DOWN | RIGHT => '├',
        m if m == UP | DOWN | LEFT => '┤',
        m if m == LEFT | RIGHT | DOWN => '┬',
        m if m == LEFT | RIGHT | UP => '┴',
        m if m == UP | DOWN | LEFT | RIGHT => '┼',
        UP => '╵',
        DOWN => '╷',
        LEFT => '╴',
        RIGHT => '╶',
        _ => ' ',
    }
}

/// Cells of one connector row: x -> (sides, priority). Higher priority wins
/// the color when edges overlap.
pub type Row = BTreeMap<u16, (u8, u8)>;

/// Add a line from the node below (center `lower_x`) to the node above
/// (center `upper_x`) to a connector row.
pub fn add_edge(row: &mut Row, lower_x: u16, upper_x: u16, priority: u8) {
    let mut put = |x: u16, mask: u8| {
        let e = row.entry(x).or_insert((0, 0));
        e.0 |= mask;
        e.1 = e.1.max(priority);
    };
    if lower_x == upper_x {
        put(lower_x, UP | DOWN);
    } else if upper_x > lower_x {
        put(lower_x, DOWN | RIGHT);
        for x in lower_x + 1..upper_x {
            put(x, LEFT | RIGHT);
        }
        put(upper_x, UP | LEFT);
    } else {
        put(lower_x, DOWN | LEFT);
        for x in upper_x + 1..lower_x {
            put(x, LEFT | RIGHT);
        }
        put(upper_x, UP | RIGHT);
    }
}

/// Where an edge leaves the lower token (at `x`) and arrives at the upper one
/// (at `nx`). Straight edges use the middle cell; edges that lean use the
/// outer cell on their side, so two edges that share a node never share a
/// cell and can't be misread as a different pair of connections.
pub fn ports(x: u16, nx: u16) -> (u16, u16) {
    match nx.cmp(&x) {
        std::cmp::Ordering::Equal => (x + 1, nx + 1),
        std::cmp::Ordering::Greater => (x + 2, nx),
        std::cmp::Ordering::Less => (x, nx + 2),
    }
}

pub fn kind_glyph(kind: NodeKind) -> char {
    crate::icons::room(kind)
}

pub fn kind_color(kind: NodeKind) -> Color {
    match kind {
        NodeKind::Fight => theme::TEXT,
        NodeKind::Elite => theme::BAD,
        NodeKind::Rest => theme::GOOD,
        NodeKind::Shop => theme::GOLD,
        NodeKind::Event => theme::KEYWORD,
        NodeKind::Treasure => theme::ACCENT,
        NodeKind::Boss => theme::POWER,
    }
}

fn kind_blurb(kind: NodeKind, quick: bool) -> &'static str {
    gloam_middle::text::room_blurb(kind, quick)
}

/// The three-cell token for a node: the same vertical bar on both sides
/// (heavy, or light once visited). One glyph on both sides means a font can't
/// draw the two differently, unlike left/right half blocks.
pub fn token(kind: NodeKind, visited: bool) -> String {
    let bar = if visited { '│' } else { '┃' };
    format!("{bar}{}{bar}", kind_glyph(kind))
}

/// Where a node's token starts, in content coordinates (3 cells wide; the boss's icon is
/// [`ICON_W`] wide and starts two cells further left).
pub(crate) fn node_pos(map: &Map, id: NodeId) -> (u16, u16) {
    let n = map.node(id);
    let x = 4 + n.col as u16 * COL_STEP;
    let floors = map.floor_count();
    let y = TOP_PAD + (floors - n.floor.min(floors)) as u16 * FLOOR_ROWS;
    (x, y)
}

/// The cells that are a room: lit when it is chosen, and where a click or tap takes it.
pub(crate) fn node_box(map: &Map, id: NodeId) -> Rect {
    let (x, y) = node_pos(map, id);
    if map.node(id).kind == NodeKind::Boss {
        Rect::new(x - 3, y - 1, ICON_W as u16 + 2, BOX_H)
    } else {
        Rect::new(x - 2, y - 1, BOX_W, BOX_H)
    }
}

/// Where the ancient's emblem sits: centered under the middle column, two rows below
/// the first floor.
pub(crate) fn emblem_pos(width: u16, floors: usize) -> (u16, u16) {
    let middle = 4 + (WIDTH as u16 / 2) * COL_STEP + 1;
    let first_floor = TOP_PAD + floors as u16 * FLOOR_ROWS;
    (middle - width / 2, first_floor + 2)
}

/// The paths between the rooms, as connector rows keyed by their y. An edge climbs from
/// its port on the lower token, bends on the middle row of the three between the floors,
/// and arrives at its port on the upper one. `priority` colors an edge `(from, to)`.
pub(crate) fn edge_rows(map: &Map, priority: impl Fn(NodeId, NodeId) -> u8) -> BTreeMap<u16, Row> {
    let mut rows: BTreeMap<u16, Row> = BTreeMap::new();
    for (id, node) in map.nodes.iter().enumerate() {
        let (x, y) = node_pos(map, id);
        for &next in &node.next {
            let (nx, _) = node_pos(map, next);
            let p = priority(id, next);
            let (lower, upper) = ports(x, nx);
            let mut put = |y: u16, x: u16, mask: u8| {
                let e = rows.entry(y).or_default().entry(x).or_insert((0, 0));
                e.0 |= mask;
                e.1 = e.1.max(p);
            };
            put(y - 1, lower, UP | DOWN);
            put(y - 3, upper, UP | DOWN);
            add_edge(rows.entry(y - 2).or_default(), lower, upper, p);
        }
    }
    rows
}

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let [map_area, side] =
        Layout::horizontal([Constraint::Length(MAP_W + 2), Constraint::Min(0)]).areas(area);
    draw_map(f, map_area, app, true);
    draw_side(f, side, app);
}

/// The map drawn over another screen, to look at: the same map, without the
/// cursor or anything to click.
pub fn draw_overlay(f: &mut Frame, area: Rect, app: &mut App) {
    use crate::view::grid::button;
    f.render_widget(Clear, area);
    let floors = app.session.run.map.floor_count();
    let rect = crate::widgets::centered(area, MAP_W + 2, area.height.min(content_rows(floors) + 2));
    draw_map(f, rect, app, false);

    let x = rect.right() + 3;
    let run = &app.session.run;
    let mut lines: Vec<Line<'static>> = vec![
        Line::styled(screens::overlay_title(run.act), bold(theme::TEXT)),
        Line::raw(""),
    ];
    match run.position.map(|p| run.map.node(p)) {
        Some(node) => lines.push(Line::from(vec![
            Span::styled(screens::YOU_ARE_AT, fg(theme::DIM)),
            Span::styled(token(node.kind, true), bold(kind_color(node.kind))),
            Span::styled(
                format!(
                    " {} (floor {})",
                    node.kind.name(),
                    gloam_middle::text::shown_floor(node.floor)
                ),
                bold(theme::TEXT),
            ),
        ])),
        None => lines.push(Line::styled(screens::NOT_SET_OUT, fg(theme::DIM))),
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled("Legend", bold(theme::TEXT)));
    for kind in [
        NodeKind::Fight,
        NodeKind::Elite,
        NodeKind::Rest,
        NodeKind::Shop,
        NodeKind::Event,
        NodeKind::Treasure,
        NodeKind::Boss,
    ] {
        lines.push(Line::from(vec![
            Span::styled(token(kind, false), bold(kind_color(kind))),
            Span::styled(format!(" {}", kind.name()), fg(theme::TEXT)),
        ]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(screens::DIMMED_ROOMS, fg(theme::DIM)));
    let h = lines.len() as u16;
    f.render_widget(
        Paragraph::new(lines),
        Rect::new(x, rect.y + 1, area.right().saturating_sub(x), h),
    );
    let close = Rect::new(x, rect.y + h + 2, 15, 3);
    button(f, close, "Close (Esc)", false);
    app.hits.push(HitRegion {
        rect: close,
        hit: Hit::LibBack,
    });
}

fn draw_map(f: &mut Frame, area: Rect, app: &mut App, interactive: bool) {
    let run: &Run = &app.session.run;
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
    let cursor_node = available.get(app.cursor).copied().filter(|_| interactive);
    let hovered = app.map_hover;
    let lit = hovered.map(|h| path_to(run, h)).unwrap_or_default();
    // A room you can pick lights up in the selection color; one further up is a peek.
    let glow = if hovered.is_none_or(|h| available.contains(&h)) {
        theme::SELECT
    } else {
        theme::PEEK
    };
    // The map is taller than most screens. It shows the room the cursor is on (or where you
    // stand) whenever that changes, and the wheel, a swipe or the page keys move it between.
    let scroll = &mut app.session.ui.map_scroll;
    scroll.report(
        inner.height as usize,
        content_rows(map.floor_count()) as usize,
        1,
        1,
    );
    let followed = cursor_node
        .or(run.position)
        .or_else(|| map.start_nodes().first().copied());
    if let Some(id) = followed {
        let b = node_box(map, id);
        // Before setting out, down to the ancient's emblem the first rooms grow from.
        let height = if run.position.is_none() {
            content_rows(map.floor_count()) - b.y
        } else {
            b.height
        };
        scroll.follow(run.act as usize * 256 + id, b.y as usize, height as usize);
    }
    if scroll.max_offset() > 0 {
        let mut bar = ScrollbarState::new(scroll.max_offset()).position(scroll.offset);
        f.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight),
            Rect::new(inner.right(), inner.y, 1, inner.height),
            &mut bar,
        );
    }
    let offset = scroll.offset as u16;
    // A cell of the content, on the screen: `None` when it is scrolled out of the frame.
    let at = |x: u16, y: u16| -> Option<(u16, u16)> {
        let y = y.checked_sub(offset)?;
        (x < inner.width && y < inner.height).then_some((inner.x + x, inner.y + y))
    };
    // A box of the content, on the screen: the part of it inside the frame.
    let on_screen = |r: Rect| -> Rect {
        let top = r.y.max(offset);
        let bottom = r.bottom().min(offset + inner.height);
        if bottom <= top {
            return Rect::default();
        }
        Rect::new(inner.x + r.x, inner.y + top - offset, r.width, bottom - top).intersection(inner)
    };

    let mut rows = edge_rows(map, |id, next| {
        let walked = run.visited.contains(&id) && run.visited.contains(&next);
        if lit.contains(&id) && lit.contains(&next) {
            3
        } else if walked {
            2
        } else if run.position == Some(id) {
            1
        } else {
            0
        }
    });
    // The ancient's emblem, with a line from it to every place you may begin.
    let ew = super::emblem::width(run.ancient);
    let (ex, ey) = emblem_pos(ew, map.floor_count());
    let middle = ex + ew / 2;
    for &id in &map.start_nodes() {
        let (x, y) = node_pos(map, id);
        let priority = if run.visited.contains(&id) {
            2
        } else if run.position.is_none() {
            1
        } else {
            0
        };
        add_edge(rows.entry(y + 1).or_default(), middle, x + 1, priority);
    }
    // Only a whole emblem: it is a picture, not text to cut.
    if let (Some((sx, sy)), Some(_)) = (at(ex, ey), at(ex, ey + super::emblem::H - 1)) {
        super::emblem::draw(f, sx, sy, run.ancient, run.position.is_some());
    }

    // The chosen room's box, under its token and the paths through it.
    if let Some(id) = cursor_node {
        let lit_box = on_screen(node_box(map, id));
        f.buffer_mut()
            .set_style(lit_box, Style::new().bg(theme::MAP_BOX));
    }

    for (y, row) in &rows {
        for (x, (mask, priority)) in row {
            let Some((sx, sy)) = at(*x, *y) else {
                continue;
            };
            let style = match priority {
                3 => bold(glow),
                2 => bold(theme::ACCENT),
                1 => fg(theme::TEXT),
                _ => fg(Color::Rgb(78, 78, 100)),
            };
            f.buffer_mut()
                .set_string(sx, sy, box_char(*mask).to_string(), style);
        }
    }

    for (id, node) in map.nodes.iter().enumerate() {
        let (x, y) = node_pos(map, id);
        let boss = node.kind == NodeKind::Boss;
        let visited = run.visited.contains(&id);
        let is_avail = available.contains(&id);
        let is_cursor = cursor_node == Some(id);
        let here = run.position == Some(id);
        let mut style = if visited {
            fg(theme::DIM)
        } else if is_avail {
            bold(kind_color(node.kind))
        } else {
            fg(kind_color(node.kind)).add_modifier(Modifier::DIM)
        };
        if here {
            style = bold(theme::SELECT);
        } else if lit.contains(&id) {
            style = bold(glow);
        }
        if is_cursor || hovered == Some(id) {
            let bg = if hovered == Some(id) && !is_avail {
                theme::PEEK
            } else {
                theme::SELECT
            };
            style = Style::new()
                .fg(Color::Black)
                .bg(bg)
                .add_modifier(Modifier::BOLD);
        }
        if let Some((sx, sy)) = at(x, y) {
            if boss {
                // The act's own boss, in its own colors, known from the first step.
                let how = if visited {
                    super::emblem::Paint::Grey
                } else if here || lit.contains(&id) || is_cursor || hovered == Some(id) {
                    super::emblem::Paint::Over(style)
                } else if is_avail {
                    super::emblem::Paint::Full
                } else {
                    super::emblem::Paint::Faded
                };
                let icon = crate::art::boss_icon(run.act_boss()).expect("a boss has an icon");
                super::emblem::paint(f, sx - 2, sy, &[icon], run.ancient, how);
            } else {
                f.buffer_mut()
                    .set_string(sx, sy, token(node.kind, visited), style);
            }
        }
        // Every room can be pointed at; only the ones ahead can be clicked. A room cut
        // off by the frame answers only where it shows.
        let rect = on_screen(node_box(map, id));
        if rect.is_empty() {
            continue;
        }
        app.hits.push(HitRegion {
            rect,
            hit: Hit::MapNode(id),
        });
        if interactive
            && is_avail
            && let Some(i) = available.iter().position(|&a| a == id)
        {
            app.hits.push(HitRegion {
                rect,
                hit: Hit::Node(i),
            });
        }
    }
}

/// The rooms on the way to `target` from where you stand (both ends
/// included), or just `target` when it can't be reached from here.
pub fn path_to(run: &Run, target: usize) -> Vec<usize> {
    run.path_to(target)
}

fn draw_side(f: &mut Frame, area: Rect, app: &mut App) {
    let can_quit = app.session.can_quit;
    let run = &app.session.run;
    let available = run.available_nodes();
    let mut lines: Vec<Line<'static>> = vec![
        Line::styled(screens::CHOOSE_PATH, bold(theme::TEXT)),
        Line::styled(screens::under_the_eye(run.ancient.name()), fg(theme::DIM)),
        Line::raw(""),
    ];
    if let Some(id) = app.map_hover.or_else(|| available.get(app.cursor).copied()) {
        let node = run.map.node(id);
        lines.push(Line::from(vec![
            Span::styled(token(node.kind, false), bold(kind_color(node.kind))),
            Span::styled(
                format!(
                    " {}  (floor {})",
                    node.kind.name(),
                    gloam_middle::text::shown_floor(node.floor)
                ),
                bold(theme::TEXT),
            ),
        ]));
        let quick = run.mode == gloam_core::run::RunMode::Quick;
        lines.push(Line::styled(kind_blurb(node.kind, quick), fg(theme::DIM)));
    } else {
        lines.push(Line::styled(screens::PATH_CLOSED, fg(theme::DIM)));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        if can_quit {
            "←/→ choose   Enter go   d deck   q quit"
        } else {
            "←/→ choose   Enter go   d deck   q menu"
        },
        fg(theme::DIM),
    ));
    lines.push(Line::styled(screens::SCROLL_HINT, fg(theme::DIM)));

    // A room tapped once (Confirm choices) waits for a second tap, or this line.
    let mut go_row = None;
    if app.armed_room().is_some() {
        lines.push(Line::raw(""));
        lines.push(Line::styled(screens::TAP_AGAIN, bold(theme::SELECT)));
        go_row = Some(lines.len());
        lines.push(Line::styled(screens::GO_IN, bold(theme::SELECT)));
    }

    // Skipped rewards can be reopened until the next room is entered.
    let mut rewards_row = None;
    if let Some(rw) = &run.rewards {
        lines.push(Line::raw(""));
        lines.push(Line::styled(screens::UNCLAIMED_REWARDS, bold(theme::GOLD)));
        let what =
            screens::unclaimed_list(rw.gold.is_some(), rw.cards.is_some(), rw.relic.is_some());
        lines.push(Line::styled(what, fg(theme::TEXT)));
        rewards_row = Some(lines.len());
        lines.push(Line::styled(
            screens::GO_BACK_FOR_REWARDS,
            bold(theme::SELECT),
        ));
    }

    // A shop or rest site just left can be walked back into until the next
    // room is entered.
    let mut return_row = None;
    if let Some(room) = &run.left_room {
        let shop = matches!(room, Room::Shop(_) | Room::QuickShop(_));
        lines.push(Line::raw(""));
        lines.push(Line::styled(screens::left_room(shop), bold(theme::GOLD)));
        return_row = Some(lines.len());
        lines.push(Line::styled(screens::GO_BACK_IN, bold(theme::SELECT)));
    }

    lines.push(Line::raw(""));
    lines.push(Line::styled("Legend", bold(theme::TEXT)));
    for kind in [
        NodeKind::Fight,
        NodeKind::Elite,
        NodeKind::Rest,
        NodeKind::Shop,
        NodeKind::Event,
        NodeKind::Treasure,
        NodeKind::Boss,
    ] {
        lines.push(Line::from(vec![
            Span::styled(token(kind, false), bold(kind_color(kind))),
            Span::styled(format!(" {}", kind.name()), fg(theme::TEXT)),
        ]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled("Relics", bold(theme::TEXT)));
    for r in &run.relics {
        let (what, price) = r.split_description();
        let mut spans = vec![
            Span::styled(format!("{}: ", r.name()), bold(theme::ACCENT)),
            Span::styled(what.to_string(), fg(theme::DIM)),
        ];
        if let Some(price) = price {
            spans.push(Span::styled(format!(" {price}"), fg(theme::BAD)));
        }
        lines.push(Line::from(spans));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        screens::deck_size(run.deck.len()),
        fg(theme::TEXT),
    ));

    let r = Rect::new(
        area.x + 2,
        area.y + 1,
        area.width.saturating_sub(4).min(80),
        area.height,
    );
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), r);
    if let Some(row) = rewards_row {
        app.hits.push(HitRegion {
            rect: Rect::new(r.x, r.y + row as u16, r.width, 1),
            hit: Hit::Rewards,
        });
    }
    if let Some(row) = go_row {
        app.hits.push(HitRegion {
            rect: Rect::new(r.x, r.y + row as u16, r.width, 1),
            hit: Hit::MapGo,
        });
    }
    if let Some(row) = return_row {
        app.hits.push(HitRegion {
            rect: Rect::new(r.x, r.y + row as u16, r.width, 1),
            hit: Hit::Return,
        });
    }
}

#[cfg(test)]
mod tests;
