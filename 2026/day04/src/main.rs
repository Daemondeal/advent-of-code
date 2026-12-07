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

#[derive(Clone, Copy)]
#[derive(Debug)]
enum Letter {
    R,
    O,
    Y,
    G,
    B,
    V,
    Any,
}

impl PartialEq for Letter {
    fn eq(&self, other: &Self) -> bool {
        matches!(self, Letter::Any)
            || matches!(other, Letter::Any)
            || core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

impl Eq for Letter {}

fn process_input(input: &str) -> Vec<Vec<Letter>> {
    input
        .trim()
        .split("\n")
        .map(|row| {
            row.trim()
                .chars()
                .map(|x| match x {
                    'r' => Letter::R,
                    'o' => Letter::O,
                    'y' => Letter::Y,
                    'g' => Letter::G,
                    'b' => Letter::B,
                    'v' => Letter::V,
                    '?' => Letter::Any,
                    _ => unreachable!(),
                })
                .collect()
        })
        .collect()
}

fn find_minimum_length(letters: &[Letter]) -> i64 {
    'outer: for l in 1..letters.len() {
        let mut subchunks: Vec<Vec<Letter>> = letters
            .chunks(l)
            .map(|chunk| chunk.to_vec())
            .collect();

        let last_idx = subchunks.len() - 1;

        while subchunks[last_idx].len() < subchunks[0].len() {
            subchunks[last_idx].push(Letter::Any);
        }


        for i in 0..subchunks.len() {
            for j in 0..subchunks.len() {
                if i != j && subchunks[i].iter().zip(subchunks[j].iter()).any(|(x, y)| *x != *y) {
                    continue 'outer;
                }

            }
        }

        return l as i64;
    }

    letters.len() as i64
}

fn solve_a(input: &str) -> i64 {
    process_input(input).iter().map(|x| find_minimum_length(x)).sum()
}

fn solve_b(input: &str) -> i64 {
    let mut total = vec![];

    for mut vec in process_input(input) {
        total.append(&mut vec);
    }

    find_minimum_length(&total)
}
