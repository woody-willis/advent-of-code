use std::fs;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-2/input-test.txt"
    } else {
        "data/day-2/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE)
        .expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    let mut total_distance: usize = 0;
    const COLOURS: [&str; 6] = ["r", "o", "y", "g", "b", "v"];
    let mut last_color_index: usize = 0;

    _input.split("")
        .for_each(|color| {
            if color.is_empty() {
                return;
            }

            let next_color_index: usize = COLOURS.iter().position(|&c| c == color).unwrap_or(0);

            if next_color_index > last_color_index {
                total_distance += next_color_index - last_color_index;
            } else if next_color_index == last_color_index {
                total_distance += COLOURS.len();
            } else {
                total_distance += COLOURS.len() - last_color_index + next_color_index;
            }

            last_color_index = next_color_index;
        });

    total_distance.to_string()
}
