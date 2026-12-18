//! The act map, drawn bottom (floor 1) to top (boss).
//!
//! Paths are drawn with box-drawing characters. Each connector row is built
//! as a grid of "which sides does a line leave this cell on" bitmasks, so
//! lines that share a cell merge into the right junction (`┬ ┴ ├ ┤ ┼`).

use crate::app::{App, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use gloam_core::map::{FLOORS, Map, NodeId, NodeKind, WIDTH};
use gloam_core::run::{Room, Run};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};
use std::collections::BTreeMap;

const COL_STEP: u16 = 8;
const MAP_W: u16 = (WIDTH as u16 - 1) * COL_STEP + 3 + 8;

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
        NodeKind::Boss => theme::POWER,
    }
}

fn kind_blurb(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Fight => "A fight against a group of enemies. Rewards: gold and a card.",
        NodeKind::Elite => "A dangerous fight. Rewards: gold, a card and a relic.",
        NodeKind::Rest => "A quiet place. Heal, or remove a card from your deck.",
        NodeKind::Shop => "Spend gold on cards, relics and card removal.",
        NodeKind::Event => {
            "Something unknown: a story with choices. A gamble, a bargain or a trap."
        }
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
    draw_map(f, map_area, app, true);
    draw_side(f, side, app);
}

/// The map drawn over another screen, to look at: the same map, without the
/// cursor or anything to click.
pub fn draw_overlay(f: &mut Frame, area: Rect, app: &mut App) {
    use crate::view::grid::button;
    f.render_widget(Clear, area);
    let rect = crate::widgets::centered(area, MAP_W + 2, area.height.min(FLOORS as u16 * 2 + 4));
    draw_map(f, rect, app, false);

    let x = rect.right() + 3;
    let run = &app.run;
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
    let cursor_node = available.get(app.cursor).copied().filter(|_| interactive);
    let origin = inner;
    let hovered = app.map_hover;
    let lit = hovered.map(|h| path_to(run, h)).unwrap_or_default();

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
    for (y, row) in &rows {
        if *y >= inner.bottom() {
            continue;
        }
        for (x, (mask, priority)) in row {
            if *x >= inner.right() {
                continue;
            }
            let style = match priority {
                3 => bold(theme::SELECT),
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
        if y >= inner.bottom() || x + 3 > inner.right() {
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
        if here || lit.contains(&id) {
            style = bold(theme::SELECT);
        }
        if is_cursor || hovered == Some(id) {
            style = Style::new()
                .fg(Color::Black)
                .bg(theme::SELECT)
                .add_modifier(Modifier::BOLD);
        }
        f.buffer_mut()
            .set_string(x, y, token(node.kind, visited), style);
        let rect = Rect::new(x.saturating_sub(1), y, 5, 1);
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
    let run = &app.run;
    let available = run.available_nodes();
    let mut lines: Vec<Line<'static>> = vec![
        Line::styled("Choose your path", bold(theme::TEXT)),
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
        lines.push(Line::styled(kind_blurb(node.kind), fg(theme::DIM)));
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
            Room::Shop(_) => "the shop",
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
mod tests {
    use super::*;

    #[test]
    fn junction_characters() {
        assert_eq!(box_char(UP | DOWN), '│');
        assert_eq!(box_char(LEFT | RIGHT), '─');
        assert_eq!(box_char(DOWN | RIGHT), '┌');
        assert_eq!(box_char(DOWN | LEFT), '┐');
        assert_eq!(box_char(UP | RIGHT), '└');
        assert_eq!(box_char(UP | LEFT), '┘');
        assert_eq!(box_char(UP | DOWN | RIGHT), '├');
        assert_eq!(box_char(UP | DOWN | LEFT), '┤');
        assert_eq!(box_char(LEFT | RIGHT | DOWN), '┬');
        assert_eq!(box_char(LEFT | RIGHT | UP), '┴');
        assert_eq!(box_char(UP | DOWN | LEFT | RIGHT), '┼');
        assert_eq!(box_char(0), ' ');
    }

    fn text(row: &Row, from: u16, to: u16) -> String {
        (from..=to)
            .map(|x| row.get(&x).map_or(' ', |(m, _)| box_char(*m)))
            .collect()
    }

    #[test]
    fn straight_up() {
        let mut row = Row::new();
        add_edge(&mut row, 5, 5, 0);
        assert_eq!(text(&row, 4, 6), " │ ");
    }

    #[test]
    fn up_and_right_makes_a_step() {
        let mut row = Row::new();
        add_edge(&mut row, 2, 6, 0);
        // The line leaves the lower node's column going right, then turns up.
        assert_eq!(text(&row, 1, 7), " ┌───┘ ");
    }

    #[test]
    fn up_and_left_makes_a_step() {
        let mut row = Row::new();
        add_edge(&mut row, 6, 2, 0);
        assert_eq!(text(&row, 1, 7), " └───┐ ");
    }

    #[test]
    fn a_fork_merges_into_a_tee() {
        let mut row = Row::new();
        add_edge(&mut row, 4, 0, 0);
        add_edge(&mut row, 4, 8, 0);
        add_edge(&mut row, 4, 4, 0);
        assert_eq!(text(&row, 0, 8), "└───┼───┘");
    }

    #[test]
    fn a_merge_makes_a_tee() {
        let mut row = Row::new();
        add_edge(&mut row, 0, 4, 0);
        add_edge(&mut row, 8, 4, 0);
        assert_eq!(text(&row, 0, 8), "┌───┴───┐");
    }

    #[test]
    fn a_leaning_edge_next_to_a_straight_one_stays_readable() {
        // a1 -> a2, a1 -> b2, b1 -> b2: tokens at 0 and 8, three cells wide.
        let mut row = Row::new();
        for (x, nx) in [(0, 0), (0, 8), (8, 8)] {
            let (lo, up) = ports(x, nx);
            add_edge(&mut row, lo, up, 0);
        }
        // a1's straight line and its lean are separate; b1 climbs by itself.
        assert_eq!(text(&row, 0, 10), " │┌─────┘│ ");
    }

    #[test]
    fn edges_sharing_a_node_never_share_a_cell() {
        // b1 at 8 feeds a2, b2 and c2; a1 and c1 feed b2 as well.
        let mut row = Row::new();
        for (x, nx) in [(8, 0), (8, 8), (8, 16), (0, 8), (16, 8)] {
            let (lo, up) = ports(x, nx);
            add_edge(&mut row, lo, up, 0);
        }
        let b2_in: Vec<u16> = vec![ports(0, 8).1, ports(8, 8).1, ports(16, 8).1];
        assert_eq!(b2_in, vec![8, 9, 10]);
        let b1_out: Vec<u16> = vec![ports(8, 0).0, ports(8, 8).0, ports(8, 16).0];
        assert_eq!(b1_out, vec![8, 9, 10]);
    }

    #[test]
    fn overlapping_edges_keep_the_highest_priority() {
        let mut row = Row::new();
        add_edge(&mut row, 2, 6, 0);
        add_edge(&mut row, 2, 6, 2);
        assert!(row.values().all(|(_, p)| *p == 2));
        // And never add sides that weren't asked for.
        assert_eq!(text(&row, 1, 7), " ┌───┘ ");
    }

    #[test]
    fn tokens_are_box_drawing_not_ascii_brackets() {
        for kind in [
            NodeKind::Fight,
            NodeKind::Elite,
            NodeKind::Rest,
            NodeKind::Shop,
            NodeKind::Event,
            NodeKind::Boss,
        ] {
            for visited in [false, true] {
                let t = token(kind, visited);
                assert_eq!(t.chars().count(), 3);
                assert!(!t.contains(['[', ']', '(', ')']), "{t}");
                // Both sides are literally the same glyph.
                let chars: Vec<char> = t.chars().collect();
                assert_eq!(chars[0], chars[2], "{t}");
            }
        }
    }
}
