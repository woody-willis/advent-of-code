use std::fs;
use itertools::Itertools;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-5/input-test.txt"
    } else {
        "data/day-5/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE).expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    let buttons: Vec<String> = _input
        .split(" ")
        .map(|btn| btn.to_string())
        .collect();
    let mut completed_nums: Vec<usize> = vec![];

    let button_combos = (0..3).map(|_| buttons.iter()).multi_cartesian_product();
    for combo in button_combos.clone() {
        let result = evaluate(combo.clone());
        if !completed_nums.contains(&result) {
            completed_nums.push(result);
        }
    }

    completed_nums.iter().sum::<usize>().to_string()
}

fn evaluate(_buttons: Vec<&String>) -> usize {
    let mut value = 0;

    for full_btn in _buttons {
        let btn = &full_btn[1..full_btn.len() - 1];
        let chars: Vec<char> = btn.chars().collect();

        if btn.len() == 1 {
            value *= 10;
            value += chars[0].to_digit(10).unwrap() as usize;
        } else if chars[0] == '*' {
            value *= chars[1].to_digit(10).unwrap() as usize;
        } else if chars[0] == '/' {
            value /= chars[1].to_digit(10).unwrap() as usize;
        } else if chars[1] == '-' {
            let from = chars[0];
            let to = chars[3];
            value = value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse::<usize>()
                .unwrap();
        } else if btn == "oct" {
            value = to_octal(value);
        } else if btn == "bksp" {
            value /= 10;
        }
    }

    value
}

fn to_octal(mut num: usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    while num > 0 {
        result += (num % 8) * place;
        place *= 10;
        num /= 8;
    }
    result
}
