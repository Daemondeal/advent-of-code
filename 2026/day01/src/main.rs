use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("USAGE: cargo run -- [input_file]");
        return;
    }

    let input = fs::read_to_string(&args[1]).unwrap();

    println!("A: {}", solve_a(&input));
    println!("B: {}", solve_b(&input));
}

fn process_input(input: &str) -> Vec<i64> {
    input.split("\n").flat_map(|x| x.parse()).collect()
}

fn solve_a(input: &str) -> i64 {
    let values = process_input(input);

    let mut counter: HashMap<i64, i64> = HashMap::new();

    for val in &values {
        match counter.get_mut(val) {
            Some(x) => {
                *x += 1;
            }
            None => {
                counter.insert(*val, 1);
            }
        }
    }


    let mut vals: Vec<(i64, i64)> = counter.into_iter().collect();

    vals.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    vals.iter().map(|(id, _)| id).take(3).product()
}

fn solve_b(input: &str) -> i64 {
    let values = process_input(input);

    let mut counter: HashMap<i64, i64> = HashMap::new();

    for val in &values {
        match counter.get_mut(val) {
            Some(x) => {
                *x += 1;
            }
            None => {
                counter.insert(*val, 1);
            }
        }
    }

    let mut vals: Vec<(i64, i64)> = counter.into_iter().collect();

    vals.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    vals.iter().map(|(id, _)| id).take(3).product()
}
