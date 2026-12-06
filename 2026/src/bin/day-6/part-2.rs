use std::fs;
use std::collections::BTreeMap;
use std::collections::HashSet;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-6/input-test.txt"
    } else {
        "data/day-6/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE).expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    let mut map: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut by_value: BTreeMap<usize, Vec<usize>> = BTreeMap::new();

    for line in _input.lines().filter(|l| !l.trim().is_empty()) {
        let (id, rest) = line.split_once('-').unwrap();
        let id: usize = id.trim().parse().unwrap();
        let connected: Vec<usize> = rest
            .split(',')
            .map(|n| n.trim().parse().unwrap())
            .collect();

        map.entry(id).or_default().extend(connected.iter().copied());
        by_value.entry(id).or_default();

        // make sure ids that only appear as connections still exist
        for c in connected {
            map.entry(c).or_default();
            by_value.entry(c).or_default().push(id);
        }
    }

    // second pass to finish map
    let edges: Vec<(usize, usize)> = map
        .iter()
        .flat_map(|(&k, v)| v.iter().map(move |&c| (k, c)))
        .collect();

    for (a, b) in edges {
        map.entry(b).or_default().push(a);
    }

    for v in map.values_mut() {
        v.sort_unstable();
        v.dedup();
    }

    let corner_light_ids: Vec<usize> = map
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    let first_corner = corner_light_ids[0];
    let mut grid: Vec<Vec<usize>> = vec![vec![first_corner]];

    // build top edge
    let neighbour_count = |node: usize| map.get(&node).map_or(0, Vec::len);
    let mut current = first_corner;

    loop {
        let top_edge = &grid[0];

        let next = map[&current]
            .iter()
            .copied()
            .find(|&n| !top_edge.contains(&n) && matches!(neighbour_count(n), 2 | 3));

        let Some(next) = next else {
            break;
        };

        grid[0].push(next);
        current = next;

        if neighbour_count(next) == 2 {
            break; // reached the opposite corner
        }
    }

    // build rest of grid
    let mut placed: HashSet<usize> = grid[0].iter().copied().collect();
    loop {
        let prev_row = grid.last().unwrap();

        // find the neighbour that hasnt been placed yet
        let next_row: Vec<usize> = prev_row
            .iter()
            .filter_map(|node|
                map[node]
                    .iter()
                    .copied()
                    .find(|n| !placed.contains(n))
            )
            .collect();

        if next_row.is_empty() {
            break;
        }

        placed.extend(&next_row);
        grid.push(next_row);
    }

    // get coordinates of id 2026
    let mut id_2026_coords = (0, 0);
    for (y, row) in grid.iter().enumerate() {
        for (x, &id) in row.iter().enumerate() {
            if id == 2026 {
                id_2026_coords = (x, y);
                break;
            }
        }
    }

    // apply calculated tranformation
    let modified_id_2026_coords = (60 - id_2026_coords.1, 26 + id_2026_coords.0);

    format!("{},{}", modified_id_2026_coords.0, modified_id_2026_coords.1)
}
