use std::collections::{BTreeMap, BTreeSet};

use itertools::{Itertools, iproduct};
use proconio::{input, is_stdin_empty};

fn main() {
    let mut g = BTreeMap::new();
    while !is_stdin_empty() {
        input! {
            s: String
        }

        let s = s
            .split_terminator(&['-', ','])
            .map(|x| x.parse::<usize>().unwrap())
            .collect_vec();
        for i in s.iter().cloned().skip(1) {
            g.entry(i).or_insert(BTreeSet::new()).insert(s[0]);
            g.entry(s[0]).or_insert(BTreeSet::new()).insert(i);
        }
    }

    let mut fg = vec![vec![0; g.len().isqrt()]; g.len().isqrt()];
    let mut used = BTreeSet::new();
    fg[0][0] = *g.iter().find(|&(_, x)| x.len() == 2).unwrap().0;
    used.insert(fg[0][0]);
    for i in 1..g.len().isqrt() {
        fg[0][i] = *g[&fg[0][i - 1]]
            .iter()
            .filter(|x| !used.contains(&x))
            .min_by_key(|x| g[&x].difference(&used).count())
            .unwrap();
        used.insert(fg[0][i]);
    }
    for (i, j) in iproduct!(1..g.len().isqrt(), 0..g.len().isqrt()) {
        fg[i][j] = *g[&fg[i - 1][j]]
            .iter()
            .filter(|x| !used.contains(&x))
            .nth(0)
            .unwrap();
        used.insert(fg[i][j]);
    }

    println!("{}", fg[g.len().isqrt() / 2][g.len().isqrt() / 2])
}
