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

fn get_distance(position: i64, ch: char) -> i64 {
    let sequence = "roygbv";

    let seq_pos = (position as usize) % sequence.len();

    if let Some(ch_pos) = sequence[seq_pos + 1..sequence.len()].find(ch) {
        (ch_pos + 1) as i64
    } else {
        let delta = (sequence.len() - seq_pos) + sequence.find(ch).unwrap();
        delta as i64
    }
}

fn solve_a(input: &str) -> i64 {
    let mut position = 0;

    for ch in input.trim().chars() {
        position += get_distance(position, ch);
    }

    position
}

fn solve_b(input: &str) -> i64 {
    let mut counts = vec![0, 0, 0, 0, 0, 0];
    let seq = "roygbv";

    for ch in input.trim().chars() {
        counts[seq.find(ch).unwrap()] += 1;
    }

    let seq_chars: Vec<char> = seq.chars().collect();

    let mut position = 0;

    while counts.iter().any(|x| *x > 0) {
        let idx_sel = counts
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if *v > 0 {
                    (i, get_distance(position, seq_chars[i]))
                } else {
                    (i, -1)
                }
            })
            .max_by_key(|x| x.1)
            .unwrap()
            .0;

        position += get_distance(position, seq_chars[idx_sel]);
        counts[idx_sel] -= 1;
    }

    position
}
