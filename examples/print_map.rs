use rand::SeedableRng;
use rand::rngs::StdRng;
use sts_tui::game::map::Map;

fn main() {
    let seed = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(42);
    println!("seed = {}", seed);
    let mut rng = StdRng::seed_from_u64(seed);
    let map = Map::new(&mut rng);
    let floors = &map.floors;
    let edges = &map.edges;
    let max_lane = 6usize;
    let rows = max_lane * 2 + 1;
    let floor_spacing = 3usize;
    let cols = if floors.is_empty() {
        1
    } else {
        1 + (floors.len() - 1) * floor_spacing
    };
    let mut chars = vec![vec![' '; cols]; rows];
    for (i, floor) in floors.iter().enumerate() {
        for node in floor {
            let row = node.lane * 2;
            let col = i * floor_spacing;
            chars[row][col] = node.node_type.letter();
        }
    }

    let mut masks = vec![vec![0u8; cols]; rows];
    for i in 0..floors.len().saturating_sub(1) {
        if let Some(list) = edges.get(i) {
            for (p_idx, c_idx) in list {
                let p = floors[i][*p_idx].lane * 2;
                let c = floors[i + 1][*c_idx].lane * 2;
                let spine = i * floor_spacing + 1;
                if p == c {
                    masks[p][spine] |= 4 | 8;
                } else if p < c {
                    masks[p][spine] |= 4 | 2;
                    masks[c][spine] |= 8 | 1;
                    for r in (p + 1)..c {
                        masks[r][spine] |= 1 | 2;
                    }
                } else {
                    masks[p][spine] |= 4 | 1;
                    masks[c][spine] |= 8 | 2;
                    for r in (c + 1)..p {
                        masks[r][spine] |= 1 | 2;
                    }
                }
                let extra_rows = if p == c { [p, c] } else { [c, c] };
                for extra in (i * floor_spacing + 2)..((i + 1) * floor_spacing) {
                    for &rr in &extra_rows {
                        masks[rr][extra] |= 4 | 8;
                    }
                }
            }
        }
    }
    for r in 0..rows {
        for col in 0..cols {
            let bits = masks[r][col];
            if bits == 0 {
                continue;
            }
            let ch = match bits {
                1 | 2 | 3 => '│',
                4 | 8 | 12 => '─',
                5 => '┘',
                6 => '┐',
                9 => '└',
                10 => '┌',
                14 => '┬',
                13 => '┴',
                7 => '┤',
                11 => '├',
                _ => '┼',
            };
            chars[r][col] = ch;
        }
    }

    for row in &chars {
        let line: String = row.iter().collect();
        if line.trim().is_empty() {
            continue;
        }
        println!("{}", line.trim_end());
    }
    println!();
    println!("Raw rooms:");
    for (i, floor) in floors.iter().enumerate() {
        let nodes = floor
            .iter()
            .map(|n| format!("{}:lane{}", n.node_type.letter(), n.lane))
            .collect::<Vec<_>>()
            .join(", ");
        println!("  floor {:>2}: {}", i, nodes);
    }
    println!();
    println!("Edges:");
    for (i, el) in edges.iter().enumerate() {
        let list = el
            .iter()
            .map(|(p, c)| format!("{}->{}", p, c))
            .collect::<Vec<_>>()
            .join(", ");
        println!("  floor {:>2}->{}: {}", i, i + 1, list);
    }
    println!();
    println!("j/k select node, Enter choose, q quit");
}