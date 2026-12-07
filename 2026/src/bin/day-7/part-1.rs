use std::fs;
use std::collections::HashMap;
use std::collections::HashSet;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-7/input-test.txt"
    } else {
        "data/day-7/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE).expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    let mut locations: HashMap<String, (isize, isize)> = HashMap::new();
    let mut visited: HashSet<String> = HashSet::new();
    let lines: Vec<String> = _input
        .lines()
        .map(|line| line.to_string())
        .collect();

    // Specific coordinates
    lines
        .iter()
        .filter(|line| line.contains(" is at "))
        .for_each(|line| {
            let (id, coords) = line.split_once(" is at ").unwrap();
            let (x, y) = coords.split_once(",").unwrap();

            locations.insert(id.to_string(), (
                x.parse::<isize>().unwrap(),
                y.parse::<isize>().unwrap(),
            ));
            visited.insert(id.to_string());
        });

    // Between coords
    let between_lines: Vec<String> = lines
        .into_iter()
        .filter(|line| (line.contains(" is between ") || line.contains(" from ")))
        .collect();
    for (i, line) in between_lines.clone().into_iter().enumerate() {
        for j in i..between_lines.len() {
            let sub_line = &between_lines[j];

            if sub_line.contains(" is between ") {
                let (id, parts) = sub_line.split_once(" is between ").unwrap();
                let (loc_1, loc_2) = parts.split_once(" and ").unwrap();
                if !visited.contains(loc_1) || !visited.contains(loc_2) {
                    continue;
                }

                let (x1, y1) = locations.get(loc_1).unwrap();
                let (x2, y2) = locations.get(loc_2).unwrap();

                let (x, y) = ((x1 + x2) / 2, (y1 + y2) / 2);
                locations.insert(id.to_string(), (x, y));
                visited.insert(id.to_string());
            } else if sub_line.contains(" is ") {
                let (id, parts) = sub_line.split_once(" is ").unwrap();
                let (coords, loc) = parts.split_once(" from ").unwrap();
                let (diff_x, diff_y) = coords.split_once(",").unwrap();
                if !visited.contains(loc) {
                    continue;
                }

                let (x1, y1) = locations.get(loc).unwrap();

                let (x, y) = (
                    x1 + diff_x.parse::<isize>().unwrap(),
                    y1 + diff_y.parse::<isize>().unwrap(),
                );
                locations.insert(id.to_string(), (x, y));
                visited.insert(id.to_string());
            }
        }

        if line.contains(" is between ") {
            let (id, parts) = line.split_once(" is between ").unwrap();
            let (loc_1, loc_2) = parts.split_once(" and ").unwrap();
            if !visited.contains(loc_1) || !visited.contains(loc_2) {
                continue;
            }

            let (x1, y1) = locations.get(loc_1).unwrap();
            let (x2, y2) = locations.get(loc_2).unwrap();

            let (x, y) = ((x1 + x2) / 2, (y1 + y2) / 2);
            locations.insert(id.to_string(), (x, y));
            visited.insert(id.to_string());
        } else if line.contains(" is ") {
            let (id, parts) = line.split_once(" is ").unwrap();
            let (coords, loc) = parts.split_once(" from ").unwrap();
            let (diff_x, diff_y) = coords.split_once(",").unwrap();
            if !visited.contains(loc) {
                continue;
            }

            let (x1, y1) = locations.get(loc).unwrap();

            let (x, y) = (
                x1 + diff_x.parse::<isize>().unwrap(),
                y1 + diff_y.parse::<isize>().unwrap(),
            );
            locations.insert(id.to_string(), (x, y));
            visited.insert(id.to_string());
        }
    }

    let (shovel_x, shovel_y) = locations.get(&"SHOVEL".to_string()).unwrap();

    format!("{},{}", shovel_x, shovel_y).to_string()
}
