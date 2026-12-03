use itertools::iproduct;
use proconio::{input, is_stdin_empty, marker::Chars};

fn main() {
    let mut v = vec![];
    while !is_stdin_empty() {
        input! {
            s: Chars
        }

        v.push(s);
    }

    let h = v.len();
    let w = v[0].len();
    let mut ans = 0;
    for l in 1..h.min(w) {
        for (i, j) in iproduct!(0..h - l, 0..w - l) {
            if v[i][j] == '#' && v[i + l][j] == '#' && v[i][j + l] == '#' && v[i + l][j + l] == '#'
            {
                ans += 1;
            }
        }
    }

    println!("{ans}")
}
