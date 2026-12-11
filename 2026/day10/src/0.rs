use std::io::{self, BufRead};

use ac_library::MinCostFlowGraph;
use itertools::{Itertools, iproduct};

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
        let mut q = std::collections::VecDeque::new();
        let mut s = vec![];
        for (i, j) in iproduct!(0..g.len(), 0..g[0].len()) {
            if g[i][j] == '@' {
                q.push_back((q.len(), (i, j)));
            } else if g[i][j] == 'S' {
                s.push((i, j));
            }
        }

        let mut dist = vec![vec![vec![!0; s.len()]; g[0].len()]; g.len()];
        for &(t, (i, j)) in &q {
            dist[i][j][t] = 0;
        }

        while let Some((t, (i, j))) = q.pop_front() {
            for &(di, dj) in &DIRS {
                let ti = i as isize + di;
                let tj = j as isize + dj;
                if ti < 0 || ti >= g.len() as isize || tj < 0 || tj >= g[0].len() as isize {
                    continue;
                }

                let ti = ti as usize;
                let tj = tj as usize;
                if dist[ti][tj][t] == !0 && g[ti][tj] != '#' {
                    dist[ti][tj][t] = dist[i][j][t] + 1;
                    q.push_back((t, (ti, tj)));
                }
            }
        }

        let mut mcf = MinCostFlowGraph::<isize>::new(2 * s.len() + 2);
        for i in 0..s.len() {
            mcf.add_edge(0, i + 2, 1, 0);
            mcf.add_edge(s.len() + i + 2, 1, 1, 0);

            for (j, &(si, sj)) in s.iter().enumerate() {
                if dist[si][sj][i] != !0 {
                    mcf.add_edge(i + 2, s.len() + j + 2, 1, dist[si][sj][i] as isize);
                }
            }
        }

        let (_, cost) = mcf.flow(0, 1, s.len() as isize);
        ans *= cost;
    }

    println!("{ans}")
}
