#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeType {
    Combat,
    Elite,
    Rest,
    Event,
    Shop,
    Treasure,
    Boss,
    Ancient,
    Unknown,
}

impl NodeType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Combat => "Combat",
            Self::Elite => "Elite",
            Self::Rest => "Rest",
            Self::Event => "Event",
            Self::Shop => "Shop",
            Self::Treasure => "Treasure",
            Self::Boss => "Boss",
            Self::Ancient => "Ancient",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MapNode {
    pub node_type: NodeType,
    pub floor: usize,
    pub lane: usize,
    pub visited: bool,
    pub revealed: bool,
}

#[derive(Clone, Debug)]
pub struct Map {
    pub floors: Vec<Vec<MapNode>>,
    pub edges: Vec<Vec<(usize, usize)>>,
    pub layer: usize,
    pub available: Vec<usize>,
    pub selected: usize,
    pub selected_node: Option<(usize, usize)>,
}

impl NodeType {
    pub fn letter(self) -> char {
        match self {
            Self::Combat => 'c',
            Self::Elite => 'E',
            Self::Rest => 'r',
            Self::Event => '?',
            Self::Shop => '$',
            Self::Treasure => 't',
            Self::Boss => 'B',
            Self::Ancient => 'A',
            Self::Unknown => '?',
        }
    }
}

impl Map {
    pub fn new(rng: &mut (impl rand::Rng + ?Sized)) -> Self {
        let mut floors: Vec<Vec<MapNode>> = Vec::new();
        let region_floors = 15usize;

        // Floor 0 (after Ancient): 3 combat choices, centered.
        let mut f0 = Vec::new();
        for lane in 2..=4 {
            f0.push(MapNode {
                node_type: NodeType::Combat,
                floor: 0,
                lane,
                visited: false,
                revealed: true,
            });
        }
        floors.push(f0);

        for i in 1..region_floors - 1 {
            let count = if i == region_floors / 2 {
                3
            } else {
                (1 + rng.r#gen_range(0..5)).min(6)
            };
            let max_lanes = 6;
            let mut lanes: Vec<usize> = (0..max_lanes).collect();
            lanes.sort();
            let mut chosen: Vec<usize> = Vec::new();
            let step = (max_lanes as f64 / count as f64).max(1.0);
            for k in 0..count {
                let idx = ((k as f64 * step + 0.5) as usize).min(max_lanes - 1);
                if !chosen.contains(&idx) {
                    chosen.push(idx);
                }
            }
            let mut lane_cursor = 0;
            while chosen.len() < count {
                if !chosen.contains(&lane_cursor) {
                    chosen.push(lane_cursor);
                }
                lane_cursor += 1;
            }
            chosen.sort();
            chosen.dedup();

            let mut row = Vec::new();
            for (_idx, lane) in chosen.iter().enumerate() {
                let t = if i == region_floors / 2 {
                    NodeType::Treasure
                } else {
                    let r = rng.r#gen::<f64>();
                    if r < 0.10 {
                        NodeType::Elite
                    } else if r < 0.18 {
                        NodeType::Rest
                    } else if r < 0.26 {
                        NodeType::Event
                    } else if r < 0.33 {
                        NodeType::Shop
                    } else if r < 0.40 {
                        NodeType::Unknown
                    } else {
                        NodeType::Combat
                    }
                };
                row.push(MapNode {
                    node_type: t,
                    floor: i,
                    lane: (*lane + 1).min(6),
                    visited: false,
                    revealed: t != NodeType::Unknown,
                });
            }
            floors.push(row);
        }

        floors.push(vec![MapNode {
            node_type: NodeType::Boss,
            floor: region_floors - 1,
            lane: 3,
            visited: false,
            revealed: true,
        }]);

        // Edges (non-crossing between floors)
        let mut edges: Vec<Vec<(usize, usize)>> = vec![Vec::new(); floors.len().saturating_sub(1)];
        for f in 0..floors.len().saturating_sub(1) {
            let cur = &floors[f];
            let next = &floors[f + 1];

            // Base edges: each current node to its nearest next node.
            let mut base: Vec<(usize, usize)> = Vec::new();
            let mut parents_for_next = vec![Vec::new(); next.len()];
            for (ci, cnode) in cur.iter().enumerate() {
                let mut best = 0;
                let mut best_dist = i32::MAX;
                let has_nonzero = next.iter().enumerate().any(|(_, nnode)| {
                    (cnode.lane as i32 - nnode.lane as i32).abs() > 0
                });
                for (ni, nnode) in next.iter().enumerate() {
                    let dist = (cnode.lane as i32 - nnode.lane as i32).abs();
                    // Do not choose a perfectly flat connection if any non-flat
                    // alternative exists.
                    if has_nonzero && dist == 0 {
                        continue;
                    }
                    if dist < best_dist {
                        best_dist = dist;
                        best = ni;
                    }
                }
                base.push((ci, best));
                parents_for_next[best].push(ci);
            }

            // Collect non-crossing extra edges for branching (bounded, horizontal).
            let mut extra: Vec<(usize, usize)> = Vec::new();
            for ci in 0..cur.len() {
                for ni in 0..next.len() {
                    if base.iter().any(|&(a, b)| a == ci && b == ni) {
                        continue;
                    }
                    let plane = cur[ci].lane as i32;
                    let clane = next[ni].lane as i32;
                    if (plane - clane).abs() > 2 {
                        continue;
                    }
                    // Do not add extra branches that are perfectly flat.
                    if plane == clane {
                        continue;
                    }
                    let mut crosses = false;
                    for (ip, jp) in &base {
                        if (*ip as i32 - ci as i32) * (*jp as i32 - ni as i32) < 0 {
                            crosses = true;
                            break;
                        }
                    }
                    for (ip, jp) in &extra {
                        if (*ip as i32 - ci as i32) * (*jp as i32 - ni as i32) < 0 {
                            crosses = true;
                            break;
                        }
                    }
                    if !crosses {
                        extra.push((ci, ni));
                    }
                }
            }

            // Probabilistically add some extras, bounded count.
            let mut added = 0usize;
            for (ci, ni) in &extra {
                if added >= cur.len() { break; }
                if false {
                    base.push((*ci, *ni));
                    parents_for_next[*ni].push(*ci);
                    added += 1;
                }
            }

            // Ensure every next node has at least one parent (non-crossing when possible).
            for ni in 0..next.len() {
                if parents_for_next[ni].is_empty() {
                    let mut best = 0;
                    let mut best_dist = i32::MAX;
                    let has_nonzero = cur.iter().enumerate().any(|(_, cnode)| {
                        (cnode.lane as i32 - next[ni].lane as i32).abs() > 0
                    });
                    for (ci, cnode) in cur.iter().enumerate() {
                        let dist = (cnode.lane as i32 - next[ni].lane as i32).abs();
                        if has_nonzero && dist == 0 {
                            continue;
                        }
                        if dist < best_dist {
                            best_dist = dist;
                            best = ci;
                        }
                    }
                    let mut crosses = false;
                    for (ip, jp) in &base {
                        if (*ip as i32 - best as i32) * (*jp as i32 - ni as i32) < 0 {
                            crosses = true;
                            break;
                        }
                    }
                    if crosses {
                        // Attach to the same parent as the nearest already-connected
                        // previous child, preserving a non-crossing layout.
                        if ni > 0 {
                             let prev_parent_val = parents_for_next[ni - 1].first().copied();
                             if let Some(prev_parent) = prev_parent_val {
                                 base.push((prev_parent, ni));
                                 parents_for_next[ni].push(prev_parent);
                            } else {
                                base.push((best, ni));
                                parents_for_next[ni].push(best);
                            }
                        } else {
                            base.push((best, ni));
                            parents_for_next[ni].push(best);
                        }
                    } else {
                        base.push((best, ni));
                        parents_for_next[ni].push(best);
                    }
                }
            }

            base.sort();
            base.dedup();
            edges[f] = base;
        }

        // Prepend an "Ancient" node that connects to every room on the
        // original first floor, centering the region around the mid lane.
        let ancient_floor = vec![MapNode {
            node_type: NodeType::Ancient,
            floor: 0,
            lane: 3,
            visited: false,
            revealed: true,
        }];
        floors.insert(0, ancient_floor);
        let mut ancient_edges: Vec<(usize, usize)> = Vec::new();
        for i in 0..floors[1].len() {
            ancient_edges.push((0, i));
        }
        edges.insert(0, ancient_edges);

        Self {
            available: vec![0],
            selected: 0,
            selected_node: None,
            layer: 0,
            floors,
            edges,
        }
    }

    pub fn current_options(&self) -> Vec<NodeType> {
        if self.layer < self.floors.len() {
            self.available
                .iter()
                .filter_map(|&i| self.floors[self.layer].get(i).map(|n| {
                    if !n.revealed && n.node_type == NodeType::Unknown {
                        NodeType::Unknown
                    } else {
                        n.node_type
                    }
                }))
                .collect()
        } else {
            Vec::new()
        }
    }

    pub fn is_finished(&self) -> bool {
        self.layer >= self.floors.len()
    }

    pub fn move_selection(&mut self, delta: i32) {
        let n = self.current_options().len();
        if n == 0 {
            return;
        }
        if delta < 0 {
            self.selected = self.selected.saturating_sub(1);
        } else {
            self.selected = (self.selected + 1).min(n.saturating_sub(1));
        }
    }

    pub fn choose(&mut self, rng: &mut (impl rand::Rng + ?Sized)) -> NodeType {
        let opts = self.available.clone();
        let idx_in_avail = self.selected.min(opts.len().saturating_sub(1));
        let node_idx = opts[idx_in_avail];
        let mut node_type = self.floors[self.layer][node_idx].node_type;

        // Reveal unknown
        if node_type == NodeType::Unknown {
            let r = rng.r#gen::<f64>();
            let t = if r < 0.55 {
                NodeType::Combat
            } else if r < 0.7 {
                NodeType::Elite
            } else if r < 0.8 {
                NodeType::Rest
            } else if r < 0.9 {
                NodeType::Shop
            } else {
                NodeType::Treasure
            };
            self.floors[self.layer][node_idx].node_type = t;
            self.floors[self.layer][node_idx].revealed = true;
            node_type = t;
        }

        self.floors[self.layer][node_idx].visited = true;
        self.selected_node = Some((self.layer, node_idx));

        self.layer += 1;
        self.selected = 0;

        if self.layer < self.floors.len() {
            let prev_floor = self.layer - 1;
            let mut children: Vec<usize> = self.edges[prev_floor]
                .iter()
                .filter(|(p, _)| *p == node_idx)
                .map(|(_, c)| *c)
                .collect();
            children.sort();
            children.dedup();
            if children.is_empty() {
                children = (0..self.floors[self.layer].len()).collect();
            }
            self.available = children;
        } else {
            self.available = Vec::new();
        }

        node_type
    }

    pub fn node_at(&self, floor: usize, idx: usize) -> Option<&MapNode> {
        self.floors.get(floor).and_then(|f| f.get(idx))
    }
}