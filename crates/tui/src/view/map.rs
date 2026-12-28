//! The act map, drawn bottom (floor 1) to top (boss).
//!
//! Paths are drawn with box-drawing characters. Each connector row is built
//! as a grid of "which sides does a line leave this cell on" bitmasks, so
//! lines that share a cell merge into the right junction (`┬ ┴ ├ ┤ ┼`).

use crate::app::{App, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use gloam_core::enemy::ICON_W;
use gloam_core::map::{Map, NodeId, NodeKind, WIDTH};
use gloam_core::run::{Room, Run};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};
use std::collections::BTreeMap;

const COL_STEP: u16 = 8;
const MAP_W: u16 = (WIDTH as u16 - 1) * COL_STEP + 3 + 8;
/// The boss icon is one row tall and gloam_core::enemy::ICON_W wide.
const BOSS_H: u16 = 1;
/// Rows of map inside the frame: the boss, a connector, two rows a floor, a connector
/// and the ancient's emblem. `floors` is the map's [`Map::floor_count`].
fn map_rows(floors: usize) -> u16 {
    BOSS_H + floors as u16 * 2 + 1 + super::emblem::H
}
/// The whole frame (it must fit the 150x40 minimum below the top bar).
fn map_h(floors: usize) -> u16 {
    map_rows(floors) + 2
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
    match kind {
        NodeKind::Fight if quick => "A fight against a group of enemies. Reward: a card.",
        NodeKind::Elite if quick => "A dangerous fight. Rewards: a card and a relic.",
        NodeKind::Shop if quick => "A free shop: take 3 offers, nothing costs anything.",
        NodeKind::Fight => "A fight against a group of enemies. Rewards: gold and a card.",
        NodeKind::Elite => "A dangerous fight. Rewards: gold, a card and a relic.",
        NodeKind::Rest => "A quiet place. Heal, or upgrade a card.",
        NodeKind::Shop => "Spend gold on cards, relics and card removal.",
        NodeKind::Event => {
            "Something unknown: a story with choices. A gamble, a bargain or a trap."
        }
        NodeKind::Treasure => "A chest. Inside is a common or uncommon relic.",
        NodeKind::Boss => "The guardian of this act.",
    }
}

/// The three-cell token for a node: the same vertical bar on both sides
/// (heavy, or light once visited). One glyph on both sides means a font can't
/// draw the two differently, unlike left/right half blocks.
pub fn token(kind: NodeKind, visited: bool) -> String {
    let bar = if visited { '│' } else { '┃' };
    format!("{bar}{}{bar}", kind_glyph(kind))
}

/// Screen position of a node's token (3 cells wide; the boss is also [`BOSS_H`] tall).
fn node_pos(map: &Map, id: NodeId, origin: Rect) -> (u16, u16) {
    let n = map.node(id);
    let x = origin.x + 4 + n.col as u16 * COL_STEP;
    let floors = map.floor_count();
    let y = if n.floor >= floors {
        origin.y
    } else {
        origin.y + ((floors - n.floor) as u16) * 2 + BOSS_H - 1
    };
    (x, y)
}

/// Where the ancient's emblem sits: centered under the middle column, two rows below
/// the first floor.
fn emblem_pos(origin: Rect, width: u16, floors: usize) -> (u16, u16) {
    let middle = origin.x + 4 + (WIDTH as u16 / 2) * COL_STEP + 1;
    let first_floor = origin.y + floors as u16 * 2 + BOSS_H - 1;
    (middle - width / 2, first_floor + 2)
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
    let rect = crate::widgets::centered(
        area,
        MAP_W + 2,
        area.height.min(map_h(app.session.run.map.floor_count())),
    );
    draw_map(f, rect, app, false);

    let x = rect.right() + 3;
    let run = &app.session.run;
    let mut lines: Vec<Line<'static>> = vec![
        Line::styled(format!("The map, act {}", run.act), bold(theme::TEXT)),
        Line::raw(""),
    ];
    match run.position.map(|p| run.map.node(p)) {
        Some(node) => lines.push(Line::from(vec![
            Span::styled("You are at ", fg(theme::DIM)),
            Span::styled(token(node.kind, true), bold(kind_color(node.kind))),
            Span::styled(
                format!(" {} (floor {})", node.kind.name(), node.floor + 1),
                bold(theme::TEXT),
            ),
        ])),
        None => lines.push(Line::styled("You have not set out yet.", fg(theme::DIM))),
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
    lines.push(Line::styled("Dimmed rooms are behind you.", fg(theme::DIM)));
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
    let origin = inner;
    let hovered = app.map_hover;
    let lit = hovered.map(|h| path_to(run, h)).unwrap_or_default();
    // A room you can pick lights up in the selection color; one further up is a peek.
    let glow = if hovered.is_none_or(|h| available.contains(&h)) {
        theme::SELECT
    } else {
        theme::PEEK
    };

    // Connector rows, keyed by the y of the row they sit on.
    let mut rows: BTreeMap<u16, Row> = BTreeMap::new();
    for (id, node) in map.nodes.iter().enumerate() {
        let (x, y) = node_pos(map, id, origin);
        for &next in &node.next {
            let (nx, _) = node_pos(map, next, origin);
            let walked = run.visited.contains(&id) && run.visited.contains(&next);
            let priority = if lit.contains(&id) && lit.contains(&next) {
                3
            } else if walked {
                2
            } else if run.position == Some(id) {
                1
            } else {
                0
            };
            if y >= 1 {
                let (lower, upper) = ports(x, nx);
                add_edge(rows.entry(y - 1).or_default(), lower, upper, priority);
            }
        }
    }
    // The ancient's emblem, with a line from it to every place you may begin.
    let ew = super::emblem::width(run.ancient);
    let (ex, ey) = emblem_pos(origin, ew, map.floor_count());
    let middle = ex + ew / 2;
    for &id in &map.start_nodes() {
        let (x, y) = node_pos(map, id, origin);
        let priority = if run.visited.contains(&id) {
            2
        } else if run.position.is_none() {
            1
        } else {
            0
        };
        add_edge(rows.entry(y + 1).or_default(), middle, x + 1, priority);
    }
    if ey + super::emblem::H <= inner.bottom() {
        super::emblem::draw(f, ex, ey, run.ancient, run.position.is_some());
    }
    for (y, row) in &rows {
        if *y >= inner.bottom() {
            continue;
        }
        for (x, (mask, priority)) in row {
            if *x >= inner.right() {
                continue;
            }
            let style = match priority {
                3 => bold(glow),
                2 => bold(theme::ACCENT),
                1 => fg(theme::TEXT),
                _ => fg(Color::Rgb(78, 78, 100)),
            };
            f.buffer_mut()
                .set_string(*x, *y, box_char(*mask).to_string(), style);
        }
    }

    for (id, node) in map.nodes.iter().enumerate() {
        let (x, y) = node_pos(map, id, origin);
        let boss = node.kind == NodeKind::Boss;
        if y + 1 > inner.bottom() || x + 3 > inner.right() {
            continue;
        }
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
            let icon = run.act_boss().boss_icon().expect("a boss has an icon");
            super::emblem::paint(f, x - 2, y, &[icon], run.ancient, how);
        } else {
            f.buffer_mut()
                .set_string(x, y, token(node.kind, visited), style);
        }
        let rect = if boss {
            Rect::new(x - 2, y, ICON_W as u16, 1)
        } else {
            Rect::new(x.saturating_sub(1), y, 5, 1)
        };
        // Every room can be pointed at; only the ones ahead can be clicked.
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
    let map = &run.map;
    let mut ahead: Vec<usize> = run.available_nodes();
    ahead.extend(run.position);
    let mut i = 0;
    while i < ahead.len() {
        for &n in &map.node(ahead[i]).next {
            if !ahead.contains(&n) {
                ahead.push(n);
            }
        }
        i += 1;
    }
    if !ahead.contains(&target) {
        return vec![target];
    }
    // Back from the target, keeping only rooms that are ahead of you.
    let mut path = vec![target];
    let mut i = 0;
    while i < path.len() {
        for (id, node) in map.nodes.iter().enumerate() {
            if node.next.contains(&path[i]) && ahead.contains(&id) && !path.contains(&id) {
                path.push(id);
            }
        }
        i += 1;
    }
    path
}

fn draw_side(f: &mut Frame, area: Rect, app: &mut App) {
    let run = &app.session.run;
    let available = run.available_nodes();
    let mut lines: Vec<Line<'static>> = vec![
        Line::styled("Choose your path", bold(theme::TEXT)),
        Line::styled(
            format!("Under the eye of {}", run.ancient.name()),
            fg(theme::DIM),
        ),
        Line::raw(""),
    ];
    if let Some(id) = app.map_hover.or_else(|| available.get(app.cursor).copied()) {
        let node = run.map.node(id);
        lines.push(Line::from(vec![
            Span::styled(token(node.kind, false), bold(kind_color(node.kind))),
            Span::styled(
                format!(" {}  (floor {})", node.kind.name(), node.floor + 1),
                bold(theme::TEXT),
            ),
        ]));
        let quick = run.mode == gloam_core::run::RunMode::Quick;
        lines.push(Line::styled(kind_blurb(node.kind, quick), fg(theme::DIM)));
    } else {
        lines.push(Line::styled("The path is closed.", fg(theme::DIM)));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        "←/→ choose   Enter go   d deck   q quit",
        fg(theme::DIM),
    ));

    // Skipped rewards can be reopened until the next room is entered.
    let mut rewards_row = None;
    if let Some(rw) = &run.rewards {
        lines.push(Line::raw(""));
        lines.push(Line::styled("Unclaimed rewards", bold(theme::GOLD)));
        let mut what: Vec<&str> = Vec::new();
        if rw.gold.is_some() {
            what.push("gold");
        }
        if rw.cards.is_some() {
            what.push("a card");
        }
        if rw.relic.is_some() {
            what.push("a relic");
        }
        lines.push(Line::styled(what.join(", "), fg(theme::TEXT)));
        rewards_row = Some(lines.len());
        lines.push(Line::styled(
            "  [r] go back for them (lost when you enter the next room)  ",
            bold(theme::SELECT),
        ));
    }

    // A shop or rest site just left can be walked back into until the next
    // room is entered.
    let mut return_row = None;
    if let Some(room) = &run.left_room {
        let what = match room {
            Room::Shop(_) | Room::QuickShop(_) => "the shop",
            _ => "the rest site",
        };
        lines.push(Line::raw(""));
        lines.push(Line::styled(format!("You left {what}"), bold(theme::GOLD)));
        return_row = Some(lines.len());
        lines.push(Line::styled("  [r] go back in  ", bold(theme::SELECT)));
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
    if let Some(row) = rewards_row {
        app.hits.push(HitRegion {
            rect: Rect::new(r.x, r.y + row as u16, r.width, 1),
            hit: Hit::Rewards,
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
