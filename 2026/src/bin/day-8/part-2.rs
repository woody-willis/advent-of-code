use std::fs;
use recursive::recursive;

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
    let start: &usize = &(
        &lines[1]
            .split(": ")
            .map(|part| part.to_string())
            .collect::<Vec<String>>()[1]
            .parse::<usize>()
            .unwrap() + 100000000000000
    );
    let length: &usize = &lines[2]
        .split(": ")
        .map(|part| part.to_string())
        .collect::<Vec<String>>()[1]
        .parse::<usize>()
        .unwrap();

    let bytes = seed.as_bytes();
    (start - 1..start - 1 + length).map(|i| get_char_at(bytes, i) as char).collect()
}

// work backwards using maths
#[recursive]
fn get_char_at(seed: &[u8], i: usize) -> u8 {
    // reached original seed
    if i < seed.len() {
        return seed[i];
    }

    // position from end of seed
    let offset = (i - seed.len()) as u64;

    // 0, 1, 3, 6, 10, ... (r*(r-1)/2)
    let mut r = (((8.0 * (offset as f64) + 1.0).sqrt() + 1.0) / 2.0) as u64;
    // correction because of rounding
    while (r * (r - 1)) / 2 > offset {
        r -= 1;
    }
    while (r * (r + 1)) / 2 <= offset {
        r += 1;
    }

    // new position
    let j = offset - (r * (r - 1)) / 2;
    let source = (2 * r - 2 - j) as usize;

    // recurse!
    get_char_at(seed, source)
}
