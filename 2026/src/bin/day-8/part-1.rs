use std::fs;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-8/input-test.txt"
    } else {
        "data/day-8/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE).expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    let lines: Vec<String> = _input
        .lines()
        .map(|line| line.to_string())
        .collect();
    let seed: &String = &lines[0]
        .split(": ")
        .map(|part| part.to_string())
        .collect::<Vec<String>>()[1];
    let start: &usize = &lines[1]
        .split(": ")
        .map(|part| part.to_string())
        .collect::<Vec<String>>()[1]
        .parse::<usize>()
        .unwrap();
    let length: &usize = &lines[2]
        .split(": ")
        .map(|part| part.to_string())
        .collect::<Vec<String>>()[1]
        .parse::<usize>()
        .unwrap();

    extend(seed, start + length)[start - 1..start - 1 + length].to_string()
}

fn extend(_seed: &str, _required_length: usize) -> String {
    let mut full_string: String = _seed.to_string();
    let mut repeat_length = 1;

    while full_string.len() < _required_length {
        for i in (repeat_length - 1..repeat_length - 1 + repeat_length).rev() {
            let next_char = full_string.chars().nth(i).expect("Character index out of bounds");
            full_string.push(next_char);
        }

        repeat_length += 1;
    }

    full_string.to_string()
}
