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
    println!("B: {}", solve_b(&input));
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Insert(i64),
    Multiply(i64),
    Divide(i64),
    Change(char, char),
    Oct,
    Backspace,
    Nop,
}

fn process_input(input: &str) -> Vec<Button> {
    let mut res: Vec<_> = input.trim()[1..input.len() - 2]
        .split("] [")
        .map(|button| {
            if button == "bksp" {
                return Button::Backspace;
            }

            if button == "oct" {
                return Button::Oct;
            }

            let chars: Vec<char> = button.chars().collect();

            if chars[0] == '*' {
                return Button::Multiply(chars[1].to_digit(10).unwrap() as i64);
            }

            if chars[0] == '/' {
                return Button::Divide(chars[1].to_digit(10).unwrap() as i64);
            }

            if chars.len() > 1 && chars[1] == '-' {
                return Button::Change(chars[0], chars[3]);
            }

            Button::Insert(chars[0].to_digit(10).unwrap() as i64)
        })
        .collect();

    res.push(Button::Nop);

    res
}

fn to_int(v: &[char]) -> i64 {
    v.iter().collect::<String>().parse::<i64>().unwrap()
}

fn to_vec(v: i64) -> Vec<char> {
    format!("{v}").chars().collect()
}

fn to_vec_oct(v: i64) -> Vec<char> {
    format!("{v:o}").chars().collect()
}

fn apply_button(display: i64, button: Button) -> i64 {
    let new_display = match button {
        Button::Insert(n) => display * 10 + n,
        Button::Multiply(n) => display * n,
        Button::Divide(n) => display / n,
        Button::Change(a, b) => {
            let mut disp = to_vec(display);
            for x in disp.iter_mut() {
                if x == &a {
                    *x = b;
                }
            }

            to_int(&disp)
        }
        Button::Oct => to_int(&to_vec_oct(display)),
        Button::Backspace => display / 10,
        Button::Nop => display,
    };

    if new_display > 9999 {
        display
    } else {
        new_display
    }
}

fn solve_a(input: &str) -> i64 {
    let buttons = process_input(input);

    let mut numbers = HashSet::new();

    for i in &buttons {
        for j in &buttons {
            for k in &buttons {
                let display = 0;

                let display = apply_button(display, *i);
                let display = apply_button(display, *j);
                let display = apply_button(display, *k);

                numbers.insert(display);
            }
        }
    }

    numbers.into_iter().sum()
}

fn solve_b(input: &str) -> i64 {
    let buttons = process_input(input);

    let mut numbers = HashSet::new();

    let mut stack = vec![];

    for b in &buttons {
        stack.push((1, *b, 0))
    }

    let depth_max = 100000;

    while let Some((depth, button, display)) = stack.pop() {
        let display = apply_button(display, button);

        if !numbers.contains(&display) && depth < depth_max {
            for b in &buttons {
                stack.push((depth + 1, *b, display))
            }
        }
        numbers.insert(display);
    }

    numbers.into_iter().sum()
}
