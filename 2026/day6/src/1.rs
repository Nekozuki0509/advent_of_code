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
    let mut A = (0, 0);
    let mut B = (0, 0);
    let mut C = (0, 0);
    let mut D = (0, 0);
    fg[0][0] = *g.iter().find(|&(_, x)| x.len() == 2).unwrap().0;
    used.insert(fg[0][0]);
    for i in 1..g.len().isqrt() as isize {
        fg[0][i as usize] = *g[&fg[0][i as usize - 1]]
            .iter()
            .filter(|x| !used.contains(&x))
            .min_by_key(|x| g[&x].difference(&used).count())
            .unwrap();
        used.insert(fg[0][i as usize]);

        match fg[0][i as usize] {
            1 => A = (0, i),
            2 => B = (0, i),
            3 => C = (0, i),
            2026 => D = (0, i),
            _ => {}
        }
    }
    for (i, j) in iproduct!(1..g.len().isqrt() as isize, 0..g.len().isqrt() as isize) {
        fg[i as usize][j as usize] = *g[&fg[i as usize - 1][j as usize]]
            .iter()
            .filter(|x| !used.contains(&x))
            .nth(0)
            .unwrap();
        used.insert(fg[i as usize][j as usize]);

        match fg[i as usize][j as usize] {
            1 => A = (i, j),
            2 => B = (i, j),
            3 => C = (i, j),
            2026 => D = (i, j),
            _ => {}
        }
    }

    let AB = (B.0 - A.0, B.1 - A.1);
    let AC = (C.0 - A.0, C.1 - A.1);

    let a = (47isize, 30isize);
    let b = (29isize, 59isize);
    let c = (56isize, 35isize);
    let ab = (b.0 - a.0, b.1 - a.1);
    let ac = (c.0 - a.0, c.1 - a.1);

    let s0 = AB.0 * AC.1 - AB.1 * AC.0;
    let s1 = ab.0 * ac.1 - ab.1 * ac.0;

    let d = if s0 / s0.abs() == s1 / s1.abs() {
        1
    } else {
        -1
    };

    let n = AB.0.pow(2) + AB.1.pow(2);
    let p = (ab.0 * AB.0 + d * ab.1 * AB.1) / n;
    let q = (ab.1 * AB.0 - d * ab.0 * AB.1) / n;
    let xe = (p, q);
    let ye = (-d * q, d * p);

    let AD = (D.0 - A.0, D.1 - A.1);

    println!(
        "{},{}",
        a.0 + AD.0 * xe.0 + AD.1 * ye.0,
        a.1 + AD.1 * ye.1 + AD.0 * xe.1
    );
}
