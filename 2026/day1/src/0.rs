use std::collections::BTreeMap;

use libs::moreiter::MoreIter;
use proconio::{input, is_stdin_empty};

fn main() {
    let mut map = BTreeMap::new();
    while !is_stdin_empty() {
        input! {
            d: usize
        }

        *map.entry(d).or_insert(0) += 1;
    }

    println!(
        "{}",
        map.into_iter()
            .right_sorted()
            .rev()
            .left()
            .take(3)
            .product::<usize>()
    )
}
