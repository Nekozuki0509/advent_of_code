use itertools::Itertools;
use proconio::{input, is_stdin_empty, marker::Chars};

fn main() {
    let mut ans = 0;
    while !is_stdin_empty() {
        input! {
            s: Chars
        }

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
    }

    println!("{ans}")
}
