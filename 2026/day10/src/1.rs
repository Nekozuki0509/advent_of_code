use std::{
    collections::VecDeque,
    io::{self, BufRead},
};

use itertools::{Itertools, iproduct};
use pathfinding::directed::astar::astar;

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn main() {
    let mut gs = vec![vec![]];
    for line in io::stdin().lock().lines() {
        let s = line.unwrap();
        if s.is_empty() {
            gs.push(vec![]);
        } else {
            gs.last_mut().unwrap().push(s.chars().collect_vec());
        }
    }

    let mut ans = 1;
    for g in gs {
        let mut q = VecDeque::new();
        for (i, j) in iproduct!(0..g.len(), 0..g[0].len()) {
            if g[i][j] == 'S' {
                q.push_back((i, j));
            }
        }

        let mut dist = vec![vec![!0usize; g[0].len()]; g.len()];
        for &(i, j) in &q {
            dist[i][j] = 0;
        }

        while let Some((i, j)) = q.pop_front() {
            for &(di, dj) in &DIRS {
                let ti = i.wrapping_add_signed(di);
                let tj = j.wrapping_add_signed(dj);
                if ti >= g.len() || tj >= g[0].len() {
                    continue;
                }

                if dist[ti][tj] == !0 && g[ti][tj] != '#' {
                    dist[ti][tj] = dist[i][j] + 1;
                    q.push_back((ti, tj));
                }
            }
        }

        let mut start = vec![];
        for (i, j) in iproduct!(0..g.len(), 0..g[0].len()) {
            if g[i][j] == '@' {
                start.push((i, j));
            }
        }

        let h = |s: &Vec<(usize, usize)>| s.iter().map(|&(i, j)| dist[i][j]).max().unwrap();
        let (_, cost) = astar(
            &start,
            |s| {
                DIRS.iter()
                    .map(|&(di, dj)| {
                        (
                            s.iter()
                                .map(|&(i, j)| {
                                    let ti = i.wrapping_add_signed(di);
                                    let tj = j.wrapping_add_signed(dj);
                                    if ti < g.len() && tj < g[0].len() && g[ti][tj] != '#' {
                                        (ti, tj)
                                    } else {
                                        (i, j)
                                    }
                                })
                                .collect_vec(),
                            1,
                        )
                    })
                    .collect_vec()
            },
            h,
            |s| h(s) == 0,
        )
        .unwrap();

        ans *= cost;
    }

    println!("{ans}")
}
