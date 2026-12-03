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
                if line[test_x] == "." {
                    continue;
                }

                let size = test_x - x;
                let test_y = y + size;

                if test_y > max_y {
                    continue;
                }

                let key: Vec<usize> = vec![x, y, size];

                if squares.contains_key(&key) {
                    continue;
                }

                if map[test_y][x] == "#" && map[test_y][test_x] == "#" {
                    squares.insert(key, "1".to_string());
                }
            }

        }
    }

    squares.iter().filter(|_| true).count().to_string()
}
