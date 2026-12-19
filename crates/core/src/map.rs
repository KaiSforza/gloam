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
/// The floors (0-based; 7, 9 or 10 as shown) one of which is all treasure chests. Not
/// floor 8, which is the rest site every path crosses.
const TREASURE_FLOORS: [usize; 3] = [6, 8, 9];
/// Every path crosses a rest site here, halfway up, as well as the one below the boss.
const MID_REST_FLOOR: usize = FLOORS / 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum NodeKind {
    Fight,
    Elite,
    Rest,
    Shop,
    /// A "?": a story with choices (see `event_room`).
    Event,
    /// A chest with a relic in it. One whole floor of each map is chests.
    Treasure,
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
            NodeKind::Treasure => "Treasure",
            NodeKind::Boss => "Boss",
        }
    }

    /// The reward table for fights; `None` for rooms without a fight.
    /// Bosses use the elite table until they get their own.
    pub fn reward_kind(self) -> Option<RoomKind> {
        match self {
            NodeKind::Fight => Some(RoomKind::Normal),
            NodeKind::Elite | NodeKind::Boss => Some(RoomKind::Elite),
            NodeKind::Rest | NodeKind::Shop | NodeKind::Event | NodeKind::Treasure => None,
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

        let treasure_floor = TREASURE_FLOORS[rng.below(TREASURE_FLOORS.len() as u32) as usize];

        // Assign kinds floor by floor, so parents are always settled first.
        let mut parents: Vec<Vec<NodeId>> = vec![Vec::new(); nodes.len()];
        for (i, n) in nodes.iter().enumerate() {
            for &c in &n.next {
                parents[c].push(i);
            }
        }
        for i in 0..boss {
            let parent_kinds: Vec<NodeKind> = parents[i].iter().map(|&p| nodes[p].kind).collect();
            nodes[i].kind = pick_kind(nodes[i].floor, &parent_kinds, treasure_floor, rng);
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

fn pick_kind(floor: usize, parents: &[NodeKind], treasure_floor: usize, rng: &mut Rng) -> NodeKind {
    if floor == 0 {
        return NodeKind::Fight;
    }
    if floor == treasure_floor {
        return NodeKind::Treasure;
    }
    if floor == FLOORS - 1 || floor == MID_REST_FLOOR {
        // A rest site halfway, and one before the boss.
        return NodeKind::Rest;
    }
    let mut weights = vec![(NodeKind::Fight, 55)];
    if floor >= ELITE_MIN_FLOOR {
        weights.push((NodeKind::Elite, 10));
    }
    // Not directly before or after a guaranteed rest site.
    if floor >= REST_MIN_FLOOR
        && floor != FLOORS - 2
        && floor != MID_REST_FLOOR - 1
        && floor != MID_REST_FLOOR + 1
    {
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
mod tests;
