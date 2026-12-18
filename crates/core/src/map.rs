//! The act map: a branching grid of rooms, climbed floor by floor.
//!
//! [`FLOORS`] floors of up to [`WIDTH`] columns, built by walking [`PATHS`]
//! random paths from the bottom to the top (paths may share nodes, split and
//! merge, but never cross). A boss node sits above the top floor.

use crate::rewards::RoomKind;
use crate::seed::Rng;
use std::collections::BTreeSet;

pub const FLOORS: usize = 15;
pub const WIDTH: usize = 7;
pub const PATHS: usize = 6;
/// Elites don't appear below this floor (0-based).
pub const ELITE_MIN_FLOOR: usize = 5;
/// Every map gets at least this many elites, where there is room for them.
pub const MIN_ELITES: usize = 3;
const SHOP_MIN_FLOOR: usize = 2;
const REST_MIN_FLOOR: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum NodeKind {
    Fight,
    Elite,
    Rest,
    Shop,
    /// A "?": a story with choices (see `event_room`).
    Event,
    Boss,
}

impl NodeKind {
    pub fn name(self) -> &'static str {
        match self {
            NodeKind::Fight => "Fight",
            NodeKind::Elite => "Elite",
            NodeKind::Rest => "Rest",
            NodeKind::Shop => "Shop",
            NodeKind::Event => "Event",
            NodeKind::Boss => "Boss",
        }
    }

    /// The reward table for fights; `None` for rooms without a fight.
    /// Bosses use the elite table until they get their own.
    pub fn reward_kind(self) -> Option<RoomKind> {
        match self {
            NodeKind::Fight => Some(RoomKind::Normal),
            NodeKind::Elite | NodeKind::Boss => Some(RoomKind::Elite),
            NodeKind::Rest | NodeKind::Shop | NodeKind::Event => None,
        }
    }

    /// Kinds that may not appear twice in a row along a path.
    fn no_repeat(self) -> bool {
        matches!(
            self,
            NodeKind::Elite | NodeKind::Rest | NodeKind::Shop | NodeKind::Event
        )
    }
}

pub type NodeId = usize;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Node {
    pub floor: usize,
    pub col: usize,
    pub kind: NodeKind,
    /// Nodes one floor up that this one connects to.
    pub next: Vec<NodeId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Map {
    /// Sorted by (floor, col). The boss is last.
    pub nodes: Vec<Node>,
}

type Edge = (usize, usize, usize); // (floor, col, next col)

impl Map {
    pub fn generate(rng: &mut Rng) -> Map {
        let mut edges: BTreeSet<Edge> = BTreeSet::new();
        let mut starts: Vec<usize> = Vec::new();
        for p in 0..PATHS {
            for _ in 0..200 {
                let start = rng.below(WIDTH as u32) as usize;
                // The second path starts apart from the first, so the player
                // always has a real choice on floor one.
                if p == 1 && starts.contains(&start) {
                    continue;
                }
                if let Some(path) = walk(start, &edges, rng) {
                    edges.extend(path);
                    starts.push(start);
                    break;
                }
            }
        }
        if edges.is_empty() {
            // Unreachable in practice; keep the map valid regardless.
            for f in 0..FLOORS - 1 {
                edges.insert((f, WIDTH / 2, WIDTH / 2));
            }
        }

        let mut coords: BTreeSet<(usize, usize)> = BTreeSet::new();
        for &(f, c, n) in &edges {
            coords.insert((f, c));
            coords.insert((f + 1, n));
        }
        let coords: Vec<(usize, usize)> = coords.into_iter().collect();
        let id_of = |f: usize, c: usize| coords.binary_search(&(f, c)).expect("node exists");

        let mut nodes: Vec<Node> = coords
            .iter()
            .map(|&(floor, col)| Node {
                floor,
                col,
                kind: NodeKind::Fight,
                next: Vec::new(),
            })
            .collect();
        for &(f, c, n) in &edges {
            let (a, b) = (id_of(f, c), id_of(f + 1, n));
            if !nodes[a].next.contains(&b) {
                nodes[a].next.push(b);
            }
        }
        for n in &mut nodes {
            n.next.sort_unstable();
        }

        let boss = nodes.len();
        for n in nodes.iter_mut().filter(|n| n.floor == FLOORS - 1) {
            n.next.push(boss);
        }
        nodes.push(Node {
            floor: FLOORS,
            col: WIDTH / 2,
            kind: NodeKind::Boss,
            next: Vec::new(),
        });

        // Assign kinds floor by floor, so parents are always settled first.
        let mut parents: Vec<Vec<NodeId>> = vec![Vec::new(); nodes.len()];
        for (i, n) in nodes.iter().enumerate() {
            for &c in &n.next {
                parents[c].push(i);
            }
        }
        for i in 0..boss {
            let parent_kinds: Vec<NodeKind> = parents[i].iter().map(|&p| nodes[p].kind).collect();
            nodes[i].kind = pick_kind(nodes[i].floor, &parent_kinds, rng);
        }
        ensure_elites(&mut nodes, &parents, rng);
        Map { nodes }
    }

    pub fn boss(&self) -> NodeId {
        self.nodes.len() - 1
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id]
    }

    pub fn floor_nodes(&self, floor: usize) -> Vec<NodeId> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.floor == floor)
            .map(|(i, _)| i)
            .collect()
    }

    /// Where the player may begin.
    pub fn start_nodes(&self) -> Vec<NodeId> {
        self.floor_nodes(0)
    }

    pub fn at(&self, floor: usize, col: usize) -> Option<NodeId> {
        self.nodes
            .iter()
            .position(|n| n.floor == floor && n.col == col)
    }
}

/// Walk one path from `start` to the top floor, never crossing `edges`.
fn walk(start: usize, edges: &BTreeSet<Edge>, rng: &mut Rng) -> Option<Vec<Edge>> {
    let mut col = start;
    let mut out = Vec::with_capacity(FLOORS - 1);
    for floor in 0..FLOORS - 1 {
        let candidates: Vec<usize> = [-1i32, 0, 1]
            .iter()
            .filter_map(|d| {
                let n = col as i32 + d;
                (0..WIDTH as i32).contains(&n).then_some(n as usize)
            })
            .filter(|&n| !crosses(edges, floor, col, n))
            .collect();
        let &next = rng.pick(&candidates)?;
        out.push((floor, col, next));
        col = next;
    }
    Some(out)
}

/// Would an edge `col -> next` on `floor` cross an existing edge?
fn crosses(edges: &BTreeSet<Edge>, floor: usize, col: usize, next: usize) -> bool {
    edges
        .iter()
        .any(|&(f, c, n)| f == floor && ((c < col && n > next) || (c > col && n < next)))
}

/// Turn ordinary fights into elites until the map has [`MIN_ELITES`] of them,
/// keeping to the rules: not too early, not before the rest site below the
/// boss, and never next to another elite.
fn ensure_elites(nodes: &mut [Node], parents: &[Vec<NodeId>], rng: &mut Rng) {
    loop {
        let elites = nodes.iter().filter(|n| n.kind == NodeKind::Elite).count();
        if elites >= MIN_ELITES {
            return;
        }
        let candidates: Vec<NodeId> = (0..nodes.len())
            .filter(|&i| {
                let n = &nodes[i];
                n.kind == NodeKind::Fight
                    && (ELITE_MIN_FLOOR..FLOORS - 1).contains(&n.floor)
                    && !parents[i].iter().any(|&p| nodes[p].kind == NodeKind::Elite)
                    && !n.next.iter().any(|&c| nodes[c].kind == NodeKind::Elite)
            })
            .collect();
        let Some(&pick) = rng.pick(&candidates) else {
            return;
        };
        nodes[pick].kind = NodeKind::Elite;
    }
}

fn pick_kind(floor: usize, parents: &[NodeKind], rng: &mut Rng) -> NodeKind {
    if floor == 0 {
        return NodeKind::Fight;
    }
    if floor == FLOORS - 1 {
        // A rest site before the boss.
        return NodeKind::Rest;
    }
    let mut weights = vec![(NodeKind::Fight, 55)];
    if floor >= ELITE_MIN_FLOOR {
        weights.push((NodeKind::Elite, 10));
    }
    // Not directly before the guaranteed rest site.
    if floor >= REST_MIN_FLOOR && floor != FLOORS - 2 {
        weights.push((NodeKind::Rest, 14));
    }
    if floor >= SHOP_MIN_FLOOR {
        weights.push((NodeKind::Shop, 6));
    }
    weights.push((NodeKind::Event, 12));
    let total: u32 = weights.iter().map(|&(_, w)| w).sum();
    for _ in 0..20 {
        let mut roll = rng.below(total);
        for &(kind, w) in &weights {
            if roll < w {
                if kind.no_repeat() && parents.contains(&kind) {
                    break;
                }
                return kind;
            }
            roll -= w;
        }
    }
    NodeKind::Fight
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn every_map_has_at_least_three_elites() {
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
}
