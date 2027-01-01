//! The act map: a branching grid of rooms, climbed floor by floor.
//!
//! [`FLOORS`] floors of up to [`WIDTH`] columns, built by walking [`PATHS`]
//! random paths from the bottom to the top (paths may share nodes, split and
//! merge, but never cross). A boss node sits above the top floor.

use crate::quick::PLAN;
use crate::rewards::RoomKind;
use crate::seed::Rng;
use std::collections::BTreeSet;

pub const FLOORS: usize = 15;
pub const WIDTH: usize = 7;
pub const PATHS: usize = 6;
/// Elites don't appear below this floor (0-based).
pub const ELITE_MIN_FLOOR: usize = 5;
/// Every map gets between these many elites.
pub const MIN_ELITES: usize = 4;
pub const MAX_ELITES: usize = 6;
/// Minimums for the whole map (the rest sites include the two all-rest floors).
pub const MIN_SHOPS: usize = 4;
pub const MIN_RESTS: usize = 6;
pub const MIN_EVENTS: usize = 8;
/// The map is cut into thirds by floor, and each kind is spread over them.
const BANDS: usize = 3;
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
    /// A map meeting every minimum. A path layout too narrow for them is walked again.
    pub fn generate(rng: &mut Rng) -> Map {
        let mut map = Map::build(rng);
        for _ in 0..50 {
            if map.meets_minimums() {
                break;
            }
            map = Map::build(rng);
        }
        map
    }

    /// The room counts, their spread, and a shop on the way from every start (with a
    /// way round it).
    pub fn meets_minimums(&self) -> bool {
        let nodes = &self.nodes;
        let kinds = [
            NodeKind::Elite,
            NodeKind::Shop,
            NodeKind::Rest,
            NodeKind::Event,
        ];
        let counts_ok = kinds.iter().all(|&k| {
            count(nodes, k, None) >= total_min(k)
                && band_min(k)
                    .into_iter()
                    .enumerate()
                    .all(|(b, min)| count(nodes, k, Some(b)) >= min)
        }) && count(nodes, NodeKind::Elite, None) <= MAX_ELITES;
        let mut shop = vec![false; nodes.len()];
        let mut free = vec![false; nodes.len()];
        for i in (0..nodes.len()).rev() {
            let n = &nodes[i];
            shop[i] = n.kind == NodeKind::Shop || n.next.iter().any(|&c| shop[c]);
            free[i] =
                n.kind != NodeKind::Shop && (n.next.is_empty() || n.next.iter().any(|&c| free[c]));
        }
        let starts: Vec<NodeId> = (0..nodes.len()).filter(|&i| nodes[i].floor == 0).collect();
        counts_ok && starts.iter().all(|&s| shop[s]) && starts.iter().any(|&s| free[s])
    }

    fn build(rng: &mut Rng) -> Map {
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
        settle_rooms(&mut nodes, &parents, treasure_floor, rng);
        Map { nodes }
    }

    /// The Quick Play route: one node per stop of [`PLAN`](crate::quick::PLAN), then the
    /// boss on the floor above.
    pub fn quick() -> Map {
        let n = PLAN.len();
        let mut nodes: Vec<Node> = PLAN
            .iter()
            .enumerate()
            .map(|(i, &kind)| Node {
                floor: i,
                col: WIDTH / 2,
                kind,
                next: vec![i + 1],
            })
            .collect();
        nodes.push(Node {
            floor: n,
            col: WIDTH / 2,
            kind: NodeKind::Boss,
            next: Vec::new(),
        });
        Map { nodes }
    }

    /// The floor the boss stands on: 15 for a normal map, 7 for a quick one.
    pub fn floor_count(&self) -> usize {
        self.nodes.last().map_or(0, |n| n.floor)
    }

    pub fn boss(&self) -> NodeId {
        self.nodes.len() - 1
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id]
    }

    /// The node, or `None` for an id outside the map (one read from a save or input).
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id)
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

/// Which third of the map a floor is in.
fn band_of(floor: usize) -> usize {
    (floor * BANDS / FLOORS).min(BANDS - 1)
}

/// The least of a kind in each third (shops, rests and events everywhere; elites
/// only where they can appear).
fn band_min(kind: NodeKind) -> [usize; BANDS] {
    match kind {
        NodeKind::Shop | NodeKind::Rest => [1, 1, 1],
        NodeKind::Event => [2, 2, 2],
        NodeKind::Elite => [0, 1, 1],
        _ => [0; BANDS],
    }
}

fn total_min(kind: NodeKind) -> usize {
    match kind {
        NodeKind::Elite => MIN_ELITES,
        NodeKind::Shop => MIN_SHOPS,
        NodeKind::Rest => MIN_RESTS,
        NodeKind::Event => MIN_EVENTS,
        _ => 0,
    }
}

fn count(nodes: &[Node], kind: NodeKind, band: Option<usize>) -> usize {
    nodes
        .iter()
        .filter(|n| {
            n.kind == kind && n.floor < FLOORS && band.is_none_or(|b| band_of(n.floor) == b)
        })
        .count()
}

/// Whether node `i` may become `kind`: the floor rules, and never next to its own kind.
fn can_host(
    nodes: &[Node],
    parents: &[Vec<NodeId>],
    i: NodeId,
    kind: NodeKind,
    treasure_floor: usize,
) -> bool {
    let n = &nodes[i];
    let f = n.floor;
    // Floors of one kind, and the first floor, are left alone.
    if f == 0 || f == treasure_floor || f == MID_REST_FLOOR || f == FLOORS - 1 {
        return false;
    }
    let floor_ok = match kind {
        NodeKind::Elite => f >= ELITE_MIN_FLOOR,
        NodeKind::Shop => f >= SHOP_MIN_FLOOR,
        NodeKind::Rest => {
            f >= REST_MIN_FLOOR
                && f != FLOORS - 2
                && f != MID_REST_FLOOR - 1
                && f != MID_REST_FLOOR + 1
        }
        NodeKind::Event => true,
        _ => false,
    };
    floor_ok
        && !parents[i]
            .iter()
            .chain(n.next.iter())
            .any(|&j| nodes[j].kind == kind)
}

/// Whether node `i` can be changed without taking a kind below its minimum:
/// plain fights always, and events only while there are spare ones.
fn donor(nodes: &[Node], i: NodeId) -> bool {
    let kind = nodes[i].kind;
    match kind {
        NodeKind::Fight => true,
        NodeKind::Event | NodeKind::Shop | NodeKind::Rest | NodeKind::Elite => {
            let b = band_of(nodes[i].floor);
            count(nodes, kind, None) > total_min(kind)
                && count(nodes, kind, Some(b)) > band_min(kind)[b]
        }
        _ => false,
    }
}

/// Turn one elite back into a fight, from a third that has more than it needs if any.
fn demote_elite(nodes: &mut [Node], rng: &mut Rng) {
    let all: Vec<NodeId> = (0..nodes.len())
        .filter(|&i| nodes[i].kind == NodeKind::Elite)
        .collect();
    let spare: Vec<NodeId> = all
        .iter()
        .copied()
        .filter(|&i| donor_band(nodes, i))
        .collect();
    let pool = if spare.is_empty() { &all } else { &spare };
    if let Some(&pick) = rng.pick(pool) {
        nodes[pick].kind = NodeKind::Fight;
    }
}

/// Whether node `i`'s third has more of its kind than that third needs.
fn donor_band(nodes: &[Node], i: NodeId) -> bool {
    let b = band_of(nodes[i].floor);
    count(nodes, nodes[i].kind, Some(b)) > band_min(nodes[i].kind)[b]
}

/// Turn one donor room into `kind` (in the third `band`, if given). False if none fits.
fn grow(
    nodes: &mut [Node],
    parents: &[Vec<NodeId>],
    treasure_floor: usize,
    kind: NodeKind,
    band: Option<usize>,
    rng: &mut Rng,
) -> bool {
    // Plain fights first, then whatever is in surplus.
    for from in [
        NodeKind::Fight,
        NodeKind::Event,
        NodeKind::Shop,
        NodeKind::Rest,
        NodeKind::Elite,
    ] {
        if from == kind {
            continue;
        }
        let candidates: Vec<NodeId> = (0..nodes.len())
            .filter(|&i| {
                nodes[i].kind == from
                    && band.is_none_or(|b| band_of(nodes[i].floor) == b)
                    && donor(nodes, i)
                    && can_host(nodes, parents, i, kind, treasure_floor)
            })
            .collect();
        if let Some(&pick) = rng.pick(&candidates) {
            nodes[pick].kind = kind;
            return true;
        }
    }
    false
}

/// Bring the map to its minimums (and no more than [`MAX_ELITES`] elites), spread
/// over the thirds of the map, then make sure every start can reach a shop.
fn settle_rooms(nodes: &mut [Node], parents: &[Vec<NodeId>], treasure_floor: usize, rng: &mut Rng) {
    while count(nodes, NodeKind::Elite, None) > MAX_ELITES {
        demote_elite(nodes, rng);
    }
    // The scarcest kinds first, so the others work around them.
    for kind in [
        NodeKind::Elite,
        NodeKind::Shop,
        NodeKind::Rest,
        NodeKind::Event,
    ] {
        for (b, min) in band_min(kind).into_iter().enumerate() {
            while count(nodes, kind, Some(b)) < min {
                if kind == NodeKind::Elite && count(nodes, kind, None) >= MAX_ELITES {
                    demote_elite(nodes, rng);
                }
                if !grow(nodes, parents, treasure_floor, kind, Some(b), rng) {
                    break;
                }
            }
        }
        while count(nodes, kind, None) < total_min(kind)
            && grow(nodes, parents, treasure_floor, kind, None, rng)
        {}
    }
    ensure_shop_paths(nodes, parents, treasure_floor, rng);
}

/// Every starting room leads to at least one shop before the boss. A path that
/// goes round it always remains: no floor is made of shops alone.
fn ensure_shop_paths(
    nodes: &mut [Node],
    parents: &[Vec<NodeId>],
    treasure_floor: usize,
    rng: &mut Rng,
) {
    let starts: Vec<NodeId> = (0..nodes.len()).filter(|&i| nodes[i].floor == 0).collect();
    for start in starts {
        let mut has = vec![false; nodes.len()];
        for i in (0..nodes.len()).rev() {
            has[i] = nodes[i].kind == NodeKind::Shop || nodes[i].next.iter().any(|&c| has[c]);
        }
        if has[start] {
            continue;
        }
        // Everything above this start.
        let mut above = vec![start];
        let mut k = 0;
        while k < above.len() {
            for &c in &nodes[above[k]].next {
                if !above.contains(&c) {
                    above.push(c);
                }
            }
            k += 1;
        }
        let candidates: Vec<NodeId> = above
            .into_iter()
            .filter(|&i| {
                donor(nodes, i)
                    && can_host(nodes, parents, i, NodeKind::Shop, treasure_floor)
                    && nodes.iter().enumerate().any(|(j, m)| {
                        j != i && m.floor == nodes[i].floor && m.kind != NodeKind::Shop
                    })
            })
            .collect();
        if let Some(&pick) = rng.pick(&candidates) {
            nodes[pick].kind = NodeKind::Shop;
        }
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
