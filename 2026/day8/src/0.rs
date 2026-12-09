use itertools::Itertools;
use proconio::{
    input,
    marker::{Chars, Usize1},
};

fn main() {
    input! {
        _: String,
        mut s: Chars,
        _: [String;2],
        ps: Usize1,
        _: [String;2],
        pl: usize
    }

    let pe = ps + pl;
    let mut now = 1;
    while s.len() < pe {
        s.append(&mut s[now - 1..now * 2 - 1].iter().rev().cloned().collect_vec());
        now += 1;
    }

    println!("{}", s[ps..pe].into_iter().collect::<String>())
}
