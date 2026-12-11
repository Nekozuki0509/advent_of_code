use std::io::{Read, stdin};

use itertools::Itertools;

fn main() {
    let mut s = String::new();
    stdin().lock().read_to_string(&mut s).unwrap();

    let mut set = vec![(2026, 2026)];
    for s in s
        .split('\n')
        .map(|s| s.split_whitespace().collect_vec())
        .filter(|x| !x.is_empty())
        .rev()
    {
        let mut next = vec![];
        for &(lo, hi) in &set {
            let (plo, phi) = if s[2] == "acc" {
                let x = s[4].parse::<isize>().unwrap();
                (lo - x, hi - x)
            } else {
                let x = s[2].parse::<isize>().unwrap();
                (x - hi, x - lo)
            };

            if s.len() == 5 {
                next.push((plo, phi));
                continue;
            }

            let y = s[8].parse::<isize>().unwrap();
            let (cond, ncond) = if s[7] == "<" {
                ((isize::MIN, y - 1), (y, isize::MAX))
            } else {
                ((y + 1, isize::MAX), (isize::MIN, y))
            };

            let a = (plo.max(cond.0), phi.min(cond.1));
            if a.0 <= a.1 {
                next.push(a);
            }

            let b = (lo.max(ncond.0), hi.min(ncond.1));
            if b.0 <= b.1 {
                next.push(b);
            }
        }

        next.sort();
        let mut merged: Vec<(isize, isize)> = vec![];
        for (l, h) in next {
            match merged.last_mut() {
                Some(m) if l <= m.1 + 1 => m.1 = m.1.max(h),
                _ => merged.push((l, h)),
            }
        }

        set = merged;
    }

    println!("{}", set.iter().map(|&(l, h)| h - l + 1).sum::<isize>())
}
