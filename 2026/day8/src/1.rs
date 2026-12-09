use proconio::{input, marker::Chars};

fn main() {
    input! {
        _: String,
        s: Chars,
        _: [String;2],
        mut ps: usize,
        _: [String;2],
        pl: usize
    }

    ps += 100_000_000_000_000;
    let mut ans = String::new();
    for i in 0..pl {
        let mut p = ps + i;
        while p > s.len() {
            let mut k = ((8 * (p - s.len())).isqrt() - 1) / 2;
            while s.len() + k * (k + 1) / 2 < p {
                k += 1;
            }
            while k > 0 && s.len() + (k - 1) * k / 2 >= p {
                k -= 1;
            }

            let j = p - (s.len() + (k - 1) * k / 2);
            p = 2 * k - j;
        }

        ans.push(s[p - 1]);
    }

    println!("{}", ans)
}
