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

fn seeded(n: u64) -> Map {
    use gloam_core::seed::{Seed, Stream};
    Map::generate(&mut Seed::from_bits(n).stream(Stream::Map))
}

#[test]
fn room_boxes_never_overlap() {
    for n in 0..200 {
        let map = seeded(n);
        let boxes: Vec<Rect> = (0..map.nodes.len()).map(|id| node_box(&map, id)).collect();
        for (a, ra) in boxes.iter().enumerate() {
            for (b, rb) in boxes.iter().enumerate().skip(a + 1) {
                assert!(
                    ra.intersection(*rb).is_empty(),
                    "seed {n}: rooms {a} {ra:?} and {b} {rb:?} overlap"
                );
            }
        }
    }
}

#[test]
fn a_box_is_centered_on_its_token() {
    let map = seeded(7);
    for id in 0..map.nodes.len() {
        let (x, y) = node_pos(&map, id);
        let want = if map.node(id).kind == NodeKind::Boss {
            Rect::new(x - 3, y - 1, 9, 3)
        } else {
            Rect::new(x - 2, y - 1, 7, 3)
        };
        assert_eq!(node_box(&map, id), want, "room {id}");
    }
}

#[test]
fn every_box_is_inside_the_map() {
    for n in 0..50 {
        let map = seeded(n);
        let rows = content_rows(map.floor_count());
        for id in 0..map.nodes.len() {
            let r = node_box(&map, id);
            assert!(
                r.right() <= MAP_W && r.bottom() <= rows,
                "seed {n} room {id}: {r:?}"
            );
        }
    }
}

#[test]
fn content_rows_of_fifteen_floors() {
    assert_eq!(content_rows(15), 63 + crate::view::emblem::H);
}

#[test]
fn an_edge_is_three_rows_tall() {
    use gloam_core::map::Node;
    let room = |floor, next: Vec<usize>| Node {
        floor,
        col: 0,
        kind: NodeKind::Fight,
        next,
    };
    let map = Map {
        nodes: vec![
            room(0, vec![1]),
            room(1, vec![2]),
            Node {
                floor: 2,
                col: 3,
                kind: NodeKind::Boss,
                next: vec![],
            },
        ],
    };
    let (x, y) = node_pos(&map, 0);
    let rows = edge_rows(&map, |_, _| 0);
    for dy in 1..=3 {
        let row = rows.get(&(y - dy)).expect("a connector row");
        assert_eq!(
            row.get(&(x + 1)).map(|c| box_char(c.0)),
            Some('│'),
            "row y-{dy}"
        );
    }
}
