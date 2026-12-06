use std::fs;
use std::collections::HashSet;
use recursive::recursive;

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
    let mut completed_nums: HashSet<usize> = HashSet::new();

    fill_visited_nums(0, &buttons, &mut completed_nums);

    completed_nums.iter().sum::<usize>().to_string()
}

#[recursive]
fn fill_visited_nums(
    _current_num: usize,
    _buttons: &Vec<String>,
    _completed_nums: &mut HashSet<usize>
) {
    let current_num = _current_num;
    for btn in _buttons {
        let new_num: usize = eval_btn(btn.to_string(), current_num);

        if new_num == current_num {
            continue;
        }
        if _completed_nums.contains(&new_num) {
            continue;
        }

        _completed_nums.insert(new_num);
        fill_visited_nums(new_num, _buttons, _completed_nums);
    }
}

fn eval_btn(_btn: String, _value: usize) -> usize {
    let btn = &_btn[1.._btn.len() - 1];
    let chars: Vec<char> = btn.chars().collect();
    let mut new_value = _value;

    if btn.len() == 1 {
        new_value *= 10;
        new_value += chars[0].to_digit(10).unwrap() as usize;
    } else if chars[0] == '*' {
        new_value *= chars[1].to_digit(10).unwrap() as usize;
    } else if chars[0] == '/' {
        new_value /= chars[1].to_digit(10).unwrap() as usize;
    } else if chars[1] == '-' {
        let from = chars[0];
        let to = chars[3];
        new_value = new_value
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse::<usize>()
            .unwrap();
    } else if btn == "oct" {
        new_value = to_octal(new_value);
    } else if btn == "bksp" {
        new_value /= 10;
    }

    if new_value.to_string().len() > 4 {
        return _value;
    }

    new_value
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
