use proconio::{input, marker::Chars};

fn main() {
    input! {
        s: Chars
    }

    let p = "roygbv";
    let mut last = 0;
    let mut ans = 0;
    for i in s {
        let i = p.find(|c| c == i).unwrap();
        if i > last {
            ans += i - last;
        } else {
            ans += 6 - last + i;
        }

        last = i;
    }

    println!("{ans}")
}
