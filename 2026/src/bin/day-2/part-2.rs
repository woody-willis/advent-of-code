use std::fs;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-2/input-test.txt"
    } else {
        "data/day-2/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE).expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    const COLOURS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut remaining = [0; COLOURS.len()];

    for color in _input.chars().filter(|color| !color.is_whitespace()) {
        let color_index = COLOURS
            .iter()
            .position(|&candidate| candidate == color)
            .expect("Input contains an unknown color");
        remaining[color_index] += 1;
    }

    let mut current_color_index = 0;
    let mut total_distance = 0;
    while remaining.iter().any(|&count| count > 0) {
        let mut next_color_index = 0;
        let mut longest_distance = 0;

        for color_index in 0..COLOURS.len() {
            if remaining[color_index] == 0 {
                continue;
            }

            let mut distance = (color_index + COLOURS.len() - current_color_index) % COLOURS.len();
            if distance == 0 {
                distance = COLOURS.len();
            }

            if distance > longest_distance {
                longest_distance = distance;
                next_color_index = color_index;
            }
        }

        total_distance += longest_distance;
        remaining[next_color_index] -= 1;
        current_color_index = next_color_index;
    }

    total_distance.to_string()
}