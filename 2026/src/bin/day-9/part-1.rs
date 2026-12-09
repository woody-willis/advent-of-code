use std::fs;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-9/input-test.txt"
    } else {
        "data/day-9/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE).expect("Could not read input file");
    println!("{}", solve(&input));
}

// O(n^2) solution so very slow
// next time i'd use recursion to achieve O(n log n)
// but this works fairly quickly in rust ~20s
fn solve(_input: &str) -> String {
    let mut grid: Vec<Vec<String>> = _input
        .lines()
        .map(|line|
            line
                .to_string()
                .chars()
                .map(|cell| cell.to_string())
                .collect()
        )
        .collect();

    for _ in 0..grid.len().pow(2) {
        run_grid_pass(&mut grid);
    }

    let mut total_print_time = 0;

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let cell = grid[y][x].clone();
            if cell == "|" {
                total_print_time += 2 * (y + 1 + x * 1000);
            } else if cell == "-" {
                total_print_time += 3 * (y + 1 + x * 1000);
            } else if cell == "F" {
                total_print_time += 5 * (y + 1 + x * 1000);
            } else if cell == "7" {
                total_print_time += 7 * (y + 1 + x * 1000);
            } else if cell == "L" {
                total_print_time += 11 * (y + 1 + x * 1000);
            } else if cell == "J" {
                total_print_time += 13 * (y + 1 + x * 1000);
            }
        }
    }

    total_print_time.to_string()
}

fn run_grid_pass(_grid: &mut Vec<Vec<String>>) {
    for y in 0.._grid.len() {
        for x in 0.._grid[y].len() {
            let cell = _grid[y][x].clone();
            if cell != "." {
                continue;
            }

            let cell_up = match y.checked_sub(1) {
                Some(up) => get_cell(_grid, x, up).unwrap(),
                None => "N".to_string(),
            };
            let cell_down = get_cell(_grid, x, y + 1).unwrap();
            let cell_left = match x.checked_sub(1) {
                Some(left) => get_cell(_grid, left, y).unwrap(),
                None => "N".to_string(),
            };
            let cell_right = get_cell(_grid, x + 1, y).unwrap();

            let up_required = cell_up == "|" || cell_up == "7" || cell_up == "F";
            let down_required = cell_down == "|" || cell_down == "L" || cell_down == "J";
            let left_required = cell_left == "-" || cell_left == "L" || cell_left == "F";
            let right_required = cell_right == "-" || cell_right == "J" || cell_right == "7";

            let up_forbidden = cell_up == "N" || (cell_up != "." && !up_required);
            let down_forbidden = cell_down == "N" || (cell_down != "." && !down_required);
            let left_forbidden = cell_left == "N" || (cell_left != "." && !left_required);
            let right_forbidden = cell_right == "N" || (cell_right != "." && !right_required);

            let shapes = ["|", "-", "L", "J", "7", "F"];
            let mut possible = Vec::new();

            for shape in shapes {
                let connects_up = shape == "|" || shape == "L" || shape == "J";
                let connects_down = shape == "|" || shape == "7" || shape == "F";
                let connects_left = shape == "-" || shape == "J" || shape == "7";
                let connects_right = shape == "-" || shape == "L" || shape == "F";

                if
                    (!up_forbidden || !connects_up) &&
                    (!down_forbidden || !connects_down) &&
                    (!left_forbidden || !connects_left) &&
                    (!right_forbidden || !connects_right) &&
                    (!up_required || connects_up) &&
                    (!down_required || connects_down) &&
                    (!left_required || connects_left) &&
                    (!right_required || connects_right)
                {
                    possible.push(shape);
                }
            }

            if possible.len() == 1 {
                _grid[y][x] = possible[0].to_string();
            }
        }
    }
}

fn get_cell(_grid: &Vec<Vec<String>>, _x: usize, _y: usize) -> Option<String> {
    if _y >= _grid.len() {
        return Some("N".to_string());
    }
    if _x >= _grid[_y].len() {
        return Some("N".to_string());
    }
    if _grid[_y][_x] == "#" {
        return Some("N".to_string());
    }

    return Some(_grid[_y][_x].clone());
}
