use super::*;
use crate::seed::{Seed, Stream};
use std::collections::HashSet;

fn map(n: u64) -> Map {
    Map::generate(&mut Seed::from_bits(n).stream(Stream::Map))
}

fn seeds() -> impl Iterator<Item = u64> {
    0..200
}

#[test]
fn events_appear_after_the_first_floor_and_never_back_to_back() {
    let mut total = 0;
    for n in seeds() {
        let map = map(n);
        for node in &map.nodes {
            if node.kind != NodeKind::Event {
                continue;
            }
            total += 1;
            assert!(node.floor >= 1, "seed {n}");
            for &next in &node.next {
                assert_ne!(map.node(next).kind, NodeKind::Event, "seed {n}");
            }
        }
    }
    assert!(total > 200, "events are common enough: {total}");
}

#[test]
fn every_path_crosses_a_rest_site_halfway_up() {
    for n in seeds() {
        let m = map(n);
        for id in m.floor_nodes(MID_REST_FLOOR) {
            assert_eq!(m.node(id).kind, NodeKind::Rest, "seed {n}");
        }
        // And none of its neighbours is a rest site as well.
        for floor in [MID_REST_FLOOR - 1, MID_REST_FLOOR + 1] {
            for id in m.floor_nodes(floor) {
                assert_ne!(m.node(id).kind, NodeKind::Rest, "seed {n} floor {floor}");
            }
        }
    }
}

#[test]
fn one_floor_between_7_and_10_is_all_treasure_chests() {
    let mut seen = HashSet::new();
    for n in seeds() {
        let m = map(n);
        let floors: Vec<usize> = (0..FLOORS)
            .filter(|&f| {
                m.floor_nodes(f)
                    .iter()
                    .any(|&i| m.node(i).kind == NodeKind::Treasure)
            })
            .collect();
        assert_eq!(floors.len(), 1, "seed {n}: exactly one treasure floor");
        let floor = floors[0];
        // Floors 7, 9 and 10 as shown; 8 is the rest site.
        assert!([6, 8, 9].contains(&floor), "seed {n}: floor {floor}");
        for id in m.floor_nodes(floor) {
            assert_eq!(m.node(id).kind, NodeKind::Treasure, "seed {n}");
        }
        seen.insert(floor);
    }
    assert_eq!(seen.len(), 3, "every one of the floors gets used");
}

#[test]
fn same_seed_same_map() {
    assert_eq!(map(5), map(5));
}

#[test]
fn different_seeds_differ() {
    let maps: HashSet<Vec<(usize, usize, NodeKind)>> = seeds()
        .map(|n| {
            map(n)
                .nodes
                .iter()
                .map(|x| (x.floor, x.col, x.kind))
                .collect()
        })
        .collect();
    assert!(maps.len() > 150, "only {} distinct maps", maps.len());
}

#[test]
fn shape_and_bounds() {
    for n in seeds() {
        let m = map(n);
        assert!(
            m.start_nodes().len() >= 2,
            "seed {n}: needs a real first choice"
        );
        assert!(m.start_nodes().len() <= PATHS);
        for node in &m.nodes[..m.boss()] {
            assert!(node.floor < FLOORS && node.col < WIDTH, "seed {n}");
        }
        let boss = m.node(m.boss());
        assert_eq!(boss.kind, NodeKind::Boss);
        assert_eq!(boss.floor, FLOORS);
        assert_eq!(
            m.nodes.iter().filter(|x| x.kind == NodeKind::Boss).count(),
            1
        );
        assert!(
            m.nodes
                .windows(2)
                .all(|w| (w[0].floor, w[0].col) < (w[1].floor, w[1].col))
        );
    }
}

fn count(m: &Map, kind: NodeKind) -> usize {
    m.nodes.iter().filter(|x| x.kind == kind).count()
}

fn count_in(m: &Map, kind: NodeKind, band: usize) -> usize {
    m.nodes
        .iter()
        .filter(|x| x.kind == kind && x.floor < FLOORS && band_of(x.floor) == band)
        .count()
}

#[test]
fn every_map_has_the_minimum_rooms_of_each_kind() {
    for n in 0..2000 {
        let m = map(n);
        for (kind, min) in [
            (NodeKind::Shop, MIN_SHOPS),
            (NodeKind::Rest, MIN_RESTS),
            (NodeKind::Event, MIN_EVENTS),
        ] {
            let got = count(&m, kind);
            assert!(got >= min, "seed {n}: {got} {kind:?}, wanted {min}");
        }
        let elites = count(&m, NodeKind::Elite);
        assert!(
            (MIN_ELITES..=MAX_ELITES).contains(&elites),
            "seed {n}: {elites} elites"
        );
    }
}

#[test]
fn rooms_are_spread_over_the_thirds_of_the_map() {
    for n in 0..2000 {
        let m = map(n);
        for kind in [
            NodeKind::Shop,
            NodeKind::Rest,
            NodeKind::Event,
            NodeKind::Elite,
        ] {
            for (band, min) in band_min(kind).into_iter().enumerate() {
                let got = count_in(&m, kind, band);
                assert!(got >= min, "seed {n}: {got} {kind:?} in third {band}");
            }
        }
    }
}

#[test]
fn every_start_reaches_a_shop_and_a_shop_can_be_dodged() {
    for n in 0..2000 {
        let m = map(n);
        let mut shop = vec![false; m.nodes.len()];
        let mut free = vec![false; m.nodes.len()];
        for i in (0..m.nodes.len()).rev() {
            let node = m.node(i);
            shop[i] = node.kind == NodeKind::Shop || node.next.iter().any(|&c| shop[c]);
            free[i] = node.kind != NodeKind::Shop
                && (node.next.is_empty() || node.next.iter().any(|&c| free[c]));
        }
        for s in m.start_nodes() {
            assert!(shop[s], "seed {n}: no shop from start {s}");
        }
        assert!(
            m.start_nodes().iter().any(|&s| free[s]),
            "seed {n}: every path crosses a shop"
        );
    }
}

#[test]
fn every_map_has_at_least_four_elites() {
    for n in 0..2000 {
        let m = map(n);
        let elites = m.nodes.iter().filter(|x| x.kind == NodeKind::Elite).count();
        assert!(elites >= MIN_ELITES, "seed {n}: only {elites} elites");
        for (i, node) in m.nodes.iter().enumerate() {
            if node.kind == NodeKind::Elite {
                assert!(node.floor >= ELITE_MIN_FLOOR, "seed {n}");
                assert!(
                    node.next.iter().all(|&c| m.node(c).kind != NodeKind::Elite),
                    "seed {n}: back-to-back elites at {i}"
                );
            }
        }
    }
}

#[test]
fn edges_go_up_one_floor_and_at_most_one_column() {
    for n in seeds() {
        let m = map(n);
        for (i, node) in m.nodes.iter().enumerate() {
            if i == m.boss() {
                assert!(node.next.is_empty());
                continue;
            }
            assert!(!node.next.is_empty(), "seed {n}: dead end at {i}");
            for &t in &node.next {
                let to = m.node(t);
                assert_eq!(to.floor, node.floor + 1, "seed {n}");
                if to.kind != NodeKind::Boss {
                    assert!(to.col.abs_diff(node.col) <= 1, "seed {n}");
                }
            }
        }
    }
}

#[test]
fn paths_never_cross() {
    for n in seeds() {
        let m = map(n);
        for floor in 0..FLOORS - 1 {
            let edges: Vec<(usize, usize)> = m
                .floor_nodes(floor)
                .into_iter()
                .flat_map(|a| {
                    let ac = m.node(a).col;
                    m.node(a)
                        .next
                        .iter()
                        .map(move |&b| (ac, b))
                        .collect::<Vec<_>>()
                })
                .map(|(ac, b)| (ac, m.node(b).col))
                .collect();
            for &(c1, n1) in &edges {
                for &(c2, n2) in &edges {
                    assert!(!(c1 < c2 && n1 > n2), "seed {n} floor {floor}: edges cross");
                }
            }
        }
    }
}

#[test]
fn everything_is_reachable_from_the_start_and_leads_to_the_boss() {
    for n in seeds() {
        let m = map(n);
        let mut seen: HashSet<NodeId> = m.start_nodes().into_iter().collect();
        let mut stack: Vec<NodeId> = seen.iter().copied().collect();
        while let Some(i) = stack.pop() {
            for &t in &m.node(i).next {
                if seen.insert(t) {
                    stack.push(t);
                }
            }
        }
        assert_eq!(seen.len(), m.nodes.len(), "seed {n}: unreachable nodes");
        assert!(seen.contains(&m.boss()));
    }
}

#[test]
fn floor_rules() {
    for n in seeds() {
        let m = map(n);
        for node in &m.nodes[..m.boss()] {
            match node.floor {
                0 => assert_eq!(node.kind, NodeKind::Fight, "seed {n}"),
                f if f == FLOORS - 1 => assert_eq!(node.kind, NodeKind::Rest, "seed {n}"),
                f => {
                    if f < ELITE_MIN_FLOOR {
                        assert_ne!(node.kind, NodeKind::Elite, "seed {n} floor {f}");
                    }
                    if f == FLOORS - 2 {
                        assert_ne!(node.kind, NodeKind::Rest, "seed {n} floor {f}");
                    }
                }
            }
        }
    }
}

#[test]
fn no_repeated_special_rooms_back_to_back() {
    for n in seeds() {
        let m = map(n);
        for node in &m.nodes[..m.boss()] {
            if !node.kind.no_repeat() {
                continue;
            }
            for &t in &node.next {
                let to = m.node(t);
                // The guaranteed pre-boss rest is exempt: it is forced.
                if to.floor == FLOORS - 1 {
                    continue;
                }
                assert_ne!(to.kind, node.kind, "seed {n}");
            }
        }
    }
}

#[test]
fn a_decent_mix_of_rooms_appears() {
    let mut kinds: HashSet<NodeKind> = HashSet::new();
    for n in seeds() {
        kinds.extend(map(n).nodes.iter().map(|x| x.kind));
    }
    for k in [
        NodeKind::Fight,
        NodeKind::Elite,
        NodeKind::Rest,
        NodeKind::Shop,
        NodeKind::Boss,
    ] {
        assert!(kinds.contains(&k), "{k:?} never generated");
    }
}

#[test]
fn reward_kinds() {
    assert_eq!(NodeKind::Fight.reward_kind(), Some(RoomKind::Normal));
    assert_eq!(NodeKind::Elite.reward_kind(), Some(RoomKind::Elite));
    assert_eq!(NodeKind::Rest.reward_kind(), None);
    assert_eq!(NodeKind::Shop.reward_kind(), None);
}

#[test]
fn lookup_by_position() {
    let m = map(1);
    let id = m.start_nodes()[0];
    let n = m.node(id);
    assert_eq!(m.at(n.floor, n.col), Some(id));
    assert_eq!(m.at(0, WIDTH + 1), None);
}

#[test]
fn get_is_none_outside_the_map() {
    let m = map(1);
    assert!(m.get(0).is_some());
    assert!(m.get(m.boss()).is_some());
    assert!(m.get(m.boss() + 1).is_none());
    assert!(m.get(usize::MAX).is_none());
}
