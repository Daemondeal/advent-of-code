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

struct Input {
    seed: String,
    start: usize,
    length: usize,
}

fn process_input(input: &str) -> Input {
    let rows = input
        .trim()
        .split("\n")
        .map(|x| x.split(": ").collect::<Vec<&str>>()[1])
        .collect::<Vec<&str>>();

    Input {
        seed: rows[0].to_owned(),
        start: rows[1].parse::<usize>().unwrap() - 1,
        length: rows[2].parse().unwrap(),
    }
}

fn solve_a(input: &str) -> String {
    let input = process_input(input);

    let mut res = input.seed.clone();

    let mut pos = 0;
    let mut len = 1;
    while res.len() < input.length + input.start {
        res += &res[pos..pos + len].chars().rev().collect::<String>();
        pos += 1;
        len += 1;
    }

    res[input.start..(input.start + input.length)].to_owned()
}

fn get_n(input: &[char], p: usize) -> char {
    let sz = input.len();

    if p < sz {
        input[p]
    } else {
        let x = (p - sz) as f64;

        // https://en.wikipedia.org/wiki/Triangular_number
        let n = (((8.0 * x + 1.0).sqrt() - 1.0) / 2.0).floor() as usize + 1;

        let np = p - sz - (n * (n - 1) / 2);

        get_n(input, (n - 1) + (n - 1) - np)
    }
}

fn solve_b(input: &str) -> String {
    let input = process_input(input);

    let mut res = "".to_owned();

    let seed_chars = input.seed.chars().collect::<Vec<_>>();

    let start = input.start + 100000000000000;
    let stop = start + input.length;

    for i in start..stop {
        res.push(get_n(&seed_chars, i));
    }

    res
}
