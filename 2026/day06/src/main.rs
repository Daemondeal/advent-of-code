use std::collections::HashMap;
use std::collections::HashSet;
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
    println!("B: {:?}", solve_b(&input));
}

struct Graph {
    nodes: Vec<i64>,
    edges: Vec<(i64, i64)>,
}

impl Graph {
    fn from_input(input: &str) -> Self {
        let mut edges = HashSet::new();
        let mut nodes = HashSet::new();

        for row in input.trim().split("\n") {
            let mut it = row.split("-");

            let start: i64 = it.next().unwrap().parse().unwrap();

            let connections = it.next().unwrap();

            nodes.insert(start);
            for conn in connections.split(",") {
                if let Ok(end) = conn.parse() {
                    nodes.insert(end);
                    edges.insert((start, end));
                    edges.insert((end, start));
                }
            }
        }

        Self {
            edges: edges.into_iter().collect(),
            nodes: nodes.into_iter().collect(),
        }
    }
}

fn to_hash(v: &[&i64]) -> HashSet<i64> {
    v.iter().map(|x| **x).collect()
}

fn to_grid(input: &str) -> Vec<Vec<i64>> {
    let graph = Graph::from_input(input);

    let l = (graph.nodes.len() as f64).sqrt().ceil() as i64;
    assert!((l * l) as usize == graph.nodes.len());

    let mut connections = HashMap::new();

    for (start, end) in &graph.edges {
        if !connections.contains_key(&start) {
            connections.insert(start, vec![]);
        }

        connections.get_mut(&start).unwrap().push(end);
    }

    let mut grid = vec![];
    for _ in 0..l {
        let mut row = vec![];
        for _ in 0..l {
            row.push(-1);
        }

        grid.push(row);
    }

    let mut already_picked = HashSet::new();

    for y in 0..l {
        let mut con_num: HashMap<i64, i64> = HashMap::new();

        for (start, end) in &graph.edges {
            let con = con_num.get(start).unwrap_or(&0i64);

            if !already_picked.contains(end) && !already_picked.contains(start) {
                con_num.insert(*start, con + 1);
            }
        }

        let mut corners = HashSet::new();
        let mut side = HashSet::new();

        for (start, n) in con_num {
            if y == l - 1 {
                match n {
                    1 => {
                        corners.insert(start);
                    }
                    2 => {
                        side.insert(start);
                    }
                    3 => {}
                    _ => unreachable!(),
                }
            } else {
                match n {
                    2 => {
                        corners.insert(start);
                    }
                    3 => {
                        side.insert(start);
                    }
                    4 => {}
                    _ => {
                        println!("ERROR: Got a count of {n} for id {start}");
                        unreachable!();
                    }
                }
            }
        }

        let y = y as usize;

        if y == 0 {
            let mut node = *corners.iter().next().unwrap();
            grid[y][0] = node;
            already_picked.insert(node);

            for pos in 1..l {
                let next_node = *connections[&node]
                    .iter()
                    .find(|x| {
                        !already_picked.contains(&x) && (side.contains(x) || corners.contains(x))
                    })
                    .unwrap();

                grid[y as usize][pos as usize] = *next_node;
                already_picked.insert(*next_node);
                node = *next_node;
            }
        } else {
            let prev_connections = to_hash(&connections[&grid[y - 1][0]]);
            let mut node = *corners
                .intersection(&prev_connections)
                .into_iter()
                .next()
                .unwrap();

            grid[y][0] = node;
            already_picked.insert(node);

            for pos in 1..l {
                let prev_connections = to_hash(&connections[&grid[y - 1][pos as usize]]);
                let new_connections = to_hash(&connections[&node]);

                node = *new_connections
                    .intersection(&prev_connections)
                    .into_iter()
                    .find(|x| !already_picked.contains(x))
                    .unwrap();

                grid[y][pos as usize] = node;

                assert!(!already_picked.contains(&node));
                already_picked.insert(node);
            }
        }
    }

    grid
}

fn solve_a(input: &str) -> i64 {
    let grid = to_grid(input);
    let l = grid.len();

    let mid = (l / 2) as usize;
    grid[mid][mid]
}

fn solve_b(input: &str) -> (i64, i64) {
    let grid = to_grid(input);
    let l = grid.len();

    let mut coords = HashMap::new();

    for y in 0..l {
        for x in 0..l {
            coords.insert(grid[y][x], (x as i64, y as i64));
        }
    }

    let (x0, y0) = coords[&1];
    let (x1, y1) = coords[&2];
    let (x2, y2) = coords[&3];

    // Test inputs
    // let (x0_p, y0_p) = (11, 20);
    // let (x1_p, y1_p) = (10, 22);
    // let (x2_p, y2_p) = (12, 20);
    // let (x, y) = coords[&7];

    let (x0_p, y0_p) = (47, 30);
    let (x1_p, y1_p) = (29, 59);
    let (x2_p, y2_p) = (56, 35);
    let (x, y) = coords[&2026];

    let dx = x0 - x1;
    let dy = y0 - y1;

    let dx_p = x0_p - x1_p;
    let dy_p = y0_p - y1_p;

    let c = (dx * dx_p - dy * dy_p) / (dx * dx - dy * dy);
    let s = (dy_p - dy * c) / dx;

    let tx = x2_p - x2 * c + y2 * s;
    let ty = y2_p - x2 * s - y2 * c;

    let xt = x * c - y * s + tx;
    let yt = x * s + y * c + ty;

    println!("dx : {dx} dy : {dy}");
    println!("dx': {dx_p} dy': {dy_p}");
    println!("s: {s} c: {c}");

    println!("{c} {s} {tx} {ty}");

    (xt, yt)
}
