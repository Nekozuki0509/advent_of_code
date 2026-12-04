use itertools::Itertools;
use proconio::{input, is_stdin_empty, marker::Chars};

fn main() {
    let mut s = vec![];
    while !is_stdin_empty() {
        input! {
            c: Chars
        }

        s.push(c);
    }

    let s = s.into_iter().flatten().collect_vec();
    let mut ans = 0;
    'l: for i in 1..=s.len() {
        let mut now = "?".repeat(i).chars().collect_vec();
        for j in s.chunks(i) {
            for (k, &c) in j.iter().enumerate() {
                if c != '?' && now[k] != '?' && now[k] != c {
                    continue 'l;
                }

                if c != '?' {
                    now[k] = c;
                }
            }
        }
        ans += i;
        break;
    }

    println!("{ans}")
}
