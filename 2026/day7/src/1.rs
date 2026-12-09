use std::{
    collections::BTreeMap,
    io::{self, BufRead},
};

use good_lp::*;
use itertools::Itertools;

fn main() {
    let mut vars = ProblemVariables::new();
    let mut pos = BTreeMap::new();
    let mut v = |name: &str, vars: &mut ProblemVariables| {
        *pos.entry(name.to_string())
            .or_insert_with(move || (vars.add_variable(), vars.add_variable()))
    };
    let parse_p = |s: &str| {
        s.split_once(',')
            .map(|(i, j)| (i.parse::<i32>().unwrap(), j.parse::<i32>().unwrap()))
            .unwrap()
    };

    let mut cons = vec![];
    for s in io::stdin().lock().lines().map(|x| x.unwrap()) {
        if s.is_empty() {
            continue;
        }

        let ss = s.split_whitespace().collect_vec();
        let (x, y) = v(ss[0], &mut vars);
        match s.clone() {
            s if s.contains("at") => {
                let (px, py) = parse_p(ss[3]);
                cons.push(Expression::from(x).eq(px));
                cons.push(Expression::from(y).eq(py));
            }
            s if s.contains("from") => {
                let (dx, dy) = parse_p(ss[2]);
                let (fx, fy) = v(ss[4], &mut vars);
                cons.push((x - fx).eq(dx));
                cons.push((y - fy).eq(dy));
            }
            s if s.contains("between") => {
                let (ax, ay) = v(ss[3], &mut vars);
                let (bx, by) = v(ss[5], &mut vars);
                cons.push((2 * x).eq(ax + bx));
                cons.push((2 * y).eq(ay + by));
            }
            _ => unreachable!(),
        };
    }

    let (tx, ty) = v("X", &mut vars);
    let mut model = vars.minimise(0).using(default_solver);
    for c in cons {
        model = model.with(c);
    }
    let sol = model.solve().unwrap();
    println!("{},{}", sol.value(tx).round(), sol.value(ty).round())
}
