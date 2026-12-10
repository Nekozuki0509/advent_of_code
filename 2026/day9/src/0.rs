use std::{cmp::Ordering, collections::VecDeque, mem::swap};

use itertools::iproduct;
use proconio::{input, is_stdin_empty, marker::Chars};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl From<(isize, isize)> for Direction {
    fn from(value: (isize, isize)) -> Self {
        match value {
            (-1, 0) => Self::Up,
            (1, 0) => Self::Down,
            (0, -1) => Self::Left,
            (0, 1) => Self::Right,
            _ => unreachable!(),
        }
    }
}

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn main() {
    let mut g = vec![];
    while !is_stdin_empty() {
        input! {
            s: Chars
        }

        g.push(s);
    }

    let h = g.len() as isize;
    let w = g[0].len() as isize;

    let mut flag = true;
    while flag {
        flag = false;

        for (i, j) in iproduct!(0..h, 0..w) {
            if g[i as usize][j as usize] != '.' {
                continue;
            }

            let mut avail = VecDeque::new();
            let mut must = VecDeque::new();
            for &(di, dj) in &DIRECTIONS {
                if i + di < 0 || j + dj < 0 || i + di >= h || j + dj >= w {
                    continue;
                }

                match ((di, dj), g[(i + di) as usize][(j + dj) as usize]) {
                    (_, '.') => avail.push_back(Direction::from((di, dj))),
                    ((-1, 0), '7' | 'F' | '|')
                    | ((1, 0), 'J' | 'L' | '|')
                    | ((0, -1), 'L' | 'F' | '-')
                    | ((0, 1), 'J' | '7' | '-') => must.push_back(Direction::from((di, dj))),
                    _ => {}
                }
            }

            let i = i as usize;
            let j = j as usize;

            if must.len() > 2 {
                unreachable!();
            } else if must.len() == 2 {
                g[i][j] = match (must.pop_front().unwrap(), must.pop_front().unwrap()) {
                    (Direction::Up, Direction::Down) => '|',
                    (Direction::Up, Direction::Left) => 'J',
                    (Direction::Up, Direction::Right) => 'L',
                    (Direction::Down, Direction::Left) => '7',
                    (Direction::Down, Direction::Right) => 'F',
                    (Direction::Left, Direction::Right) => '-',
                    _ => unreachable!(),
                };

                flag = true;
            } else if must.len() + avail.len() == 2 {
                let mut f = must.pop_front().or_else(|| avail.pop_front()).unwrap();
                let mut s = avail.pop_front().unwrap();
                if f.cmp(&s) == Ordering::Greater {
                    swap(&mut f, &mut s);
                }
                g[i][j] = match (f, s) {
                    (Direction::Up, Direction::Down) => '|',
                    (Direction::Up, Direction::Left) => 'J',
                    (Direction::Up, Direction::Right) => 'L',
                    (Direction::Down, Direction::Left) => '7',
                    (Direction::Down, Direction::Right) => 'F',
                    (Direction::Left, Direction::Right) => '-',
                    _ => unreachable!(),
                };
                flag = true;
            }
        }
    }

    let mut ans = 0;
    for (i, j) in iproduct!(0..h as usize, 0..w as usize) {
        ans += match g[i][j] {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        } * (1 + i + 1000 * j);
    }

    println!("{ans}")
}
