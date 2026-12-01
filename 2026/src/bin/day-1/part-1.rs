use std::fs;

fn main() {
    let input = fs::read_to_string("day-1/input.txt")
        .expect("Could not read day-1/input.txt");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    todo!("Implement Day 1, Part 1")
}
