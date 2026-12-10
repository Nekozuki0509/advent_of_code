use itertools::{Itertools, iproduct};
use proconio::{input, is_stdin_empty, marker::Chars};
use varisat::{ExtendFormula, Lit, Solver};

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const SHAPES: [(char, [usize; 2], usize); 6] = [
    ('|', [0, 1], 2),
    ('-', [2, 3], 3),
    ('F', [1, 3], 5),
    ('7', [1, 2], 7),
    ('L', [0, 3], 11),
    ('J', [0, 2], 13),
];

fn main() {
    let mut g = vec![];
    while !is_stdin_empty() {
        input! {
            s: Chars
        }

        g.push(s);
    }

    let (h, w) = (g.len(), g[0].len());
    let open = |i: isize, j: isize| {
        0 <= i && i < h as isize && 0 <= j && j < w as isize && g[i as usize][j as usize] != '#'
    };

    let mut solver = Solver::new();
    let mut edge = vec![vec![[None::<Lit>; 4]; w]; h];
    let mut edges = vec![];
    for (i, j, d) in iproduct!(0..h, 0..w, [1, 3]) {
        let (ni, nj) = (i as isize + DIRS[d].0, j as isize + DIRS[d].1);
        if open(i as isize, j as isize) && open(ni, nj) {
            let (ni, nj) = (ni as usize, nj as usize);
            let v = solver.new_lit();
            edge[i][j][d] = Some(v);
            edge[ni][nj][d ^ 1] = Some(v);
            edges.push((v, (i, j), (ni, nj)));
        }
    }

    for (i, j) in iproduct!(0..h, 0..w) {
        if g[i][j] == '#' {
            continue;
        }

        let lits = edge[i][j].iter().flatten().copied().collect_vec();
        for c in lits.iter().combinations(3) {
            solver.add_clause(&c.iter().map(|&&l| !l).collect_vec());
        }
        for c in lits.iter().combinations(lits.len().saturating_sub(1)) {
            solver.add_clause(&c.into_iter().copied().collect_vec());
        }

        if let Some(&(_, ds, _)) = SHAPES.iter().find(|s| s.0 == g[i][j]) {
            for d in 0..4 {
                match edge[i][j][d] {
                    Some(l) => solver.add_clause(&[if ds.contains(&d) { l } else { !l }]),
                    None => {}
                }
            }
        }
    }

    let n = iproduct!(0..h, 0..w)
        .filter(|&(i, j)| g[i][j] != '#')
        .count();
    loop {
        solver.solve().unwrap();

        let model = solver.model().unwrap();
        let on = |l: Lit| model[l.index()] == l;

        let mut comp = vec![vec![!0; w]; h];
        let mut comps = vec![];
        for (si, sj) in iproduct!(0..h, 0..w) {
            if g[si][sj] == '#' || comp[si][sj] != !0 {
                continue;
            }

            let c = comps.len();
            let mut cells = vec![(si, sj)];
            comp[si][sj] = c;
            let mut k = 0;
            while k < cells.len() {
                let (i, j) = cells[k];
                k += 1;
                for d in 0..4 {
                    if edge[i][j][d].is_some_and(|l| on(l)) {
                        let (ni, nj) = (
                            (i as isize + DIRS[d].0) as usize,
                            (j as isize + DIRS[d].1) as usize,
                        );
                        if comp[ni][nj] == !0 {
                            comp[ni][nj] = c;
                            cells.push((ni, nj));
                        }
                    }
                }
            }

            comps.push(cells.len());
        }

        if comps.len() == 1 && comps[0] == n {
            let mut ans = 0;
            for (i, j) in iproduct!(0..h, 0..w) {
                let has = |d: usize| edge[i][j][d].is_some_and(|l| on(l));
                if let Some(&(_, _, base)) = SHAPES.iter().find(|s| has(s.1[0]) && has(s.1[1])) {
                    ans += base * (1 + i + 1000 * j);
                }
            }

            println!("{ans}");
            return;
        }

        for c in 0..comps.len() {
            let cut = edges
                .iter()
                .filter(|(_, (a, b), (x, y))| (comp[*a][*b] == c) != (comp[*x][*y] == c))
                .map(|e| e.0)
                .collect_vec();
            solver.add_clause(&cut);
        }
    }
}
