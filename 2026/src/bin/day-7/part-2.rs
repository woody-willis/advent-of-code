use std::fs;
use z3::{ Config, Context, SatResult, Solver, ast::Real };
use std::collections::BTreeSet;

fn main() {
    const TESTING: bool = false;
    const INPUT_FILE: &str = if TESTING {
        "data/day-7/input-test.txt"
    } else {
        "data/day-7/input.txt"
    };

    let input = fs::read_to_string(INPUT_FILE).expect("Could not read input file");
    println!("{}", solve(&input));
}

fn solve(_input: &str) -> String {
    let mut names = BTreeSet::new();
    let mut equations: Vec<String> = vec![];
    let lines: Vec<String> = _input
        .lines()
        .map(|line| line.to_string())
        .collect();

    lines.iter().for_each(|line| {
        if line.contains(" is at ") {
            let (id, coords) = line.split_once(" is at ").unwrap();
            let (x, y) = coords.split_once(",").unwrap();
            let (x_name, y_name) = (id.to_owned() + "_x", id.to_owned() + "_y");

            names.insert(x_name.clone());
            names.insert(y_name.clone());

            equations.push(format!("(= {} {})", x_name.clone(), lit(x)));
            equations.push(format!("(= {} {})", y_name.clone(), lit(y)));
        } else if line.contains(" is between ") {
            let (id, parts) = line.split_once(" is between ").unwrap();
            let (loc_1, loc_2) = parts.split_once(" and ").unwrap();
            let (x_name, y_name) = (id.to_owned() + "_x", id.to_owned() + "_y");
            let (loc_1_x_name, loc_1_y_name) = (loc_1.to_owned() + "_x", loc_1.to_owned() + "_y");
            let (loc_2_x_name, loc_2_y_name) = (loc_2.to_owned() + "_x", loc_2.to_owned() + "_y");

            names.insert(x_name.clone());
            names.insert(y_name.clone());
            names.insert(loc_1_x_name.clone());
            names.insert(loc_1_y_name.clone());
            names.insert(loc_2_x_name.clone());
            names.insert(loc_2_y_name.clone());

            equations.push(
                format!(
                    "(= {} ( / ( + {} {} ) 2 ))",
                    x_name.clone(),
                    loc_1_x_name.clone(),
                    loc_2_x_name.clone()
                )
            );
            equations.push(
                format!(
                    "(= {} ( / ( + {} {} ) 2 ))",
                    y_name.clone(),
                    loc_1_y_name.clone(),
                    loc_2_y_name.clone()
                )
            );
        } else if line.contains(" is ") {
            let (id, parts) = line.split_once(" is ").unwrap();
            let (coords, loc) = parts.split_once(" from ").unwrap();
            let (diff_x, diff_y) = coords.split_once(",").unwrap();
            let (x_name, y_name) = (id.to_owned() + "_x", id.to_owned() + "_y");
            let (loc_x_name, loc_y_name) = (loc.to_owned() + "_x", loc.to_owned() + "_y");

            names.insert(x_name.clone());
            names.insert(y_name.clone());
            names.insert(loc_x_name.clone());
            names.insert(loc_y_name.clone());

            equations.push(
                format!("(= {} (+ {} {}))", x_name.clone(), loc_x_name.clone(), lit(diff_x))
            );
            equations.push(
                format!("(= {} (+ {} {}))", y_name.clone(), loc_y_name.clone(), lit(diff_y))
            );
        }
    });

    let mut smt = String::new();
    for n in &names {
        smt += &format!("(declare-const {n} Real)\n");
    }
    for eq in &equations {
        smt += &format!("(assert {eq})\n");
    }

    let solver = Solver::new();
    solver.load_smtlib2(smt).expect("failed to parse SMT-LIB2");

    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model().unwrap();

            let x_x = model.eval(&Real::new_const("X_x"), true).unwrap();
            let x_y = model.eval(&Real::new_const("X_y"), true).unwrap();

            if let (Some((nx, dx)), Some((ny, dy))) = (x_x.as_rational(), x_y.as_rational()) {
                println!("{},{}", (nx as f64) / (dx as f64), (ny as f64) / (dy as f64));
            }
        }
        other => println!("{other:?}"),
    }

    "done".to_string()
}

fn lit(s: &str) -> String {
    let n: i64 = s.trim().parse().expect("bad number");
    if n < 0 {
        format!("(- {})", -n)
    } else {
        n.to_string()
    }
}
