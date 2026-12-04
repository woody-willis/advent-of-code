use std::fs;
use itertools::Itertools;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-4/input-test.txt"
    } else {
        "data/day-4/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE).expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    let mut total_instructions = 0;
    let barcode: Vec<char> = _input.split('\n').collect::<String>().chars().collect();

    const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    'barcode_loop: for i in 0..barcode.len() {
        let incomplete_instruction = barcode[0..i + 1].to_vec();
        let mut instruction = incomplete_instruction.clone();
        let mut variable_indexes = vec![];

        for (j, color) in incomplete_instruction.clone().into_iter().enumerate() {
            if color != '?' {
                continue;
            }

            for repeat_idx in (j + incomplete_instruction.len()..barcode.len()).step_by(
                incomplete_instruction.len()
            ) {
                if barcode[repeat_idx] == '?' {
                    continue;
                }
                instruction[j] = barcode[repeat_idx].clone();
                break;
            }

            if instruction[j] == '?' {
                variable_indexes.push(j);
            }
        }

        let instruction_combos = COLORS.iter()
            .copied()
            .combinations_with_replacement(variable_indexes.len())
            .map(|combo| {
                let mut out = instruction.clone();
                for (v, &idx) in combo.into_iter().zip(&variable_indexes) {
                    out[idx] = v;
                }
                out
            });

        for instruction in instruction_combos {
            if test(&barcode, &instruction) {
                total_instructions += instruction.len();
                break 'barcode_loop;
            }
        }
    }

    total_instructions.to_string()
}

fn test(_barcode: &Vec<char>, _instructions: &Vec<char>) -> bool {
    let mut current_index = 0;

    for i in 0.._barcode.len() {
        if current_index >= _instructions.len() {
            current_index = 0;
        }

        let expected_color = _instructions[current_index].clone();
        let actual_color = _barcode[i].clone();
        if expected_color != actual_color && actual_color != '?' {
            return false;
        }

        current_index += 1;
    }

    true
}
