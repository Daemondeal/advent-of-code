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

struct Map {
    m: Vec<Vec<bool>>,
}

impl Map {
    fn parse_input(input: &str) -> Self {
        Map {
            m: input
                .trim()
                .split("\n")
                .map(|x| x.chars().map(|c| c == '#').collect())
                .collect(),
        }
    }

    fn width(&self) -> i64 {
        return self.m[0].len() as i64;
    }

    fn height(&self) -> i64 {
        return self.m.len() as i64;
    }

    fn is_set(&self, x: i64, y: i64) -> bool {
        x >= 0 && x < self.width() && y >= 0 && y < self.height() && self.m[y as usize][x as usize]
    }
}

fn solve_a(input: &str) -> i64 {
    let map = Map::parse_input(input);

    let width = map.width();
    let height = map.height();
    let mut squares = 0;

    for x in 0..(width - 1) {
        for y in 0..(height - 1) {
            if !map.is_set(x, y) {
                continue;
            }

            let max_side = (width - x).min(height - y);

            for s in 1..max_side {
                if [(x + s, y), (x, y + s), (x + s, y + s)]
                    .into_iter()
                    .all(|(dx, dy)| map.is_set(dx, dy))
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn solve_b(input: &str) -> i64 {
    let map = Map::parse_input(input);

    let width = map.width();
    let height = map.height();
    let mut squares = 0;

    let max_side = ((width * width + height * height) as f64).sqrt().ceil() as i64;

    for x in 0..(width - 1) {
        for y in 0..(height - 1) {
            if !map.is_set(x, y) {
                continue;
            }

            for s in 1..max_side as i64 {
                for min in 0..s {
                    let maj = s - min;

                    if [
                        (x + maj, y + min),
                        (x + maj - min, y + min + maj),
                        (x - min, y + maj),
                    ]
                    .into_iter()
                    .all(|(dx, dy)| map.is_set(dx, dy))
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}
