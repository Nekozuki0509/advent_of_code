use std::{
    io::{BufRead, stdin},
    mem::swap,
};

use itertools::Itertools;

fn main() {
    let mut acc = 2026;
    for line in stdin().lock().lines() {
        let s = line.unwrap();
        let s = s.split_whitespace().collect_vec();
        let ans = if s[2] == "acc" {
            acc + s[4].parse::<isize>().unwrap()
        } else {
            s[2].parse::<isize>().unwrap() - acc
        };

        if s.len() == 5 {
            acc = ans;
        } else {
            let mut x = acc;
            let mut y = s[8].parse::<isize>().unwrap();
            if s[7] == ">" {
                swap(&mut x, &mut y);
            }

            if x < y {
                acc = ans;
            }
        }
    }

    println!("{acc}")
}
