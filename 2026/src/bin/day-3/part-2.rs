use std::fs;
use std::collections::HashMap;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-3/input-test.txt"
    } else {
        "data/day-3/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE)
        .expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    let mut squares: HashMap<Vec<usize>, String> = HashMap::new();
    let map: Vec<Vec<String>> = _input.split("\n")
        .map(|line| line.split("").map(|cell| cell.to_string()).collect()).collect();

    let max_y = map.len() - 1;

    for (y, line) in map.iter().enumerate() {

        for (x, cell) in line.iter().enumerate() {
            if cell != "#" {
                continue;
            }

            let max_x = line.len() - 1;

            for test_x in (x+1)..max_x {
                for test_y in y..max_y {
                    if map[test_y][test_x] == "." {
                        continue;
                    }

                    let diff_x = test_x - x;
                    let diff_y = test_y - y;

                    let key: Vec<usize> = vec![x, y, diff_x, diff_y];

                    if squares.contains_key(&key) {
                        continue;
                    }

                    if diff_y > x {
                        continue;
                    }

                    if y + diff_y > max_y ||
                        y + diff_x > max_y ||
                        y + diff_x + diff_y > max_y ||
                        x + diff_x > max_x ||
                        x - diff_y + diff_x > max_x {
                        continue;
                    }

                    // Test for rotation
                    let cell_1 = &map[y + diff_y][x + diff_x];
                    let cell_2 = &map[y + diff_x][x - diff_y];
                    let cell_3 = &map[y + diff_x + diff_y][x - diff_y + diff_x];

                    if cell_1 == "#" && cell_2 == "#" && cell_3 == "#" {
                        squares.insert(key, "1".to_string());
                    }
                }
            }

        }
    }

    squares.iter().filter(|_| true).count().to_string()
}
