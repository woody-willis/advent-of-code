use std::fs;
use std::collections::HashMap;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-1/input-test.txt"
    } else {
        "data/day-1/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE)
        .expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    let mut occurences = HashMap::new();
    
    _input.split("\n")
        .map(|line| line.parse::<i32>().unwrap())
        .for_each(|num| {
            *occurences.entry(num).or_insert(0) += 1;
        });

    let mut sorted: Vec<_> = occurences.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));
    let bottom_3: Vec<_> = sorted.into_iter().take(3).collect();

    let product = bottom_3.iter().map(|(num, _)| **num).product::<i32>();
    product.to_string()
}
