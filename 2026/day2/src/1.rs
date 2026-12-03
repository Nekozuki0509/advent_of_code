use std::collections::BTreeMap;

use itertools::Itertools;
use proconio::{input, marker::Chars};

fn main() {
    input! {
        s: Chars
    }

    let mut map = BTreeMap::new();
    map.insert('r', 1);
    for i in s {
        *map.entry(i).or_insert(0) += 1;
    }

    let mut ans = 0;
    for (_, &n) in &map {
        ans += 6 * (n - 1);
    }

    let p = "oygbvr";
    for (i, j) in map
        .into_iter()
        .map(|(c, _)| p.find(c).unwrap())
        .sorted()
        .rev()
        .tuple_windows()
    {
        if j > i {
            ans += j - i;
        } else {
            ans += 6 - i + j;
        }
    }

    println!("{ans}")
}
