use std::collections::BTreeSet;

use itertools::Itertools;
use libs::moreiter::MoreIter;
use proconio::{input, is_stdin_empty};

#[derive(Clone)]
enum Button {
    Number(char),
    Mul(usize),
    Div(usize),
    Replace(String, String),
    Oct,
    None,
}

fn main() {
    let mut v = vec![Button::None];
    while !is_stdin_empty() {
        input! {
            s: String
        }

        match &s[1..s.len() - 1] {
            "oct" => v.push(Button::Oct),
            "bksp" => v.push(Button::Div(10)),
            s if s.starts_with('*') => v.push(Button::Mul(
                s.chars().nth(1).unwrap().to_digit(10).unwrap() as usize,
            )),
            s if s.starts_with('/') => v.push(Button::Div(
                s.chars().nth(1).unwrap().to_digit(10).unwrap() as usize,
            )),
            s if s.contains("->") => v.push(Button::Replace(
                s.chars().nth(0).unwrap().to_string(),
                s.chars().nth(3).unwrap().to_string(),
            )),
            s => v.push(Button::Number(s.chars().nth(0).unwrap())),
        }
    }

    let mut set = BTreeSet::new();
    for i in v.into_iter().combinations_with_replacement(3) {
        for i in i.into_iter().permutations(3) {
            let mut now = 0;
            for j in i {
                match j {
                    Button::Number(i) => {
                        let mut tmp = now.to_string();
                        tmp.push(i);
                        now = tmp.parse().unwrap();
                    }
                    Button::Mul(i) => now *= i,
                    Button::Div(i) => now /= i,
                    Button::Replace(i, j) => now = now.to_string().replace(&i, &j).parse().unwrap(),
                    Button::Oct => now = format!("{:o}", now).parse().unwrap(),
                    _ => {}
                }
            }
            set.insert(now);
        }
    }

    println!("{}", set.into_iter().sume());
}
