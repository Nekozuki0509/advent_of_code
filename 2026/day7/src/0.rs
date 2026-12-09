use std::{collections::BTreeMap, io};

use itertools::Itertools;

enum Instruction {
    At((isize, isize)),
    From(String, (isize, isize)),
    Between(String, String),
}

fn main() {
    let mut instructions = BTreeMap::new();
    let mut s = String::new();
    while let Ok(_) = io::stdin().read_line(&mut s) {
        if s.is_empty() {
            break;
        }

        let ss = s.split_whitespace().collect_vec();
        match s.clone() {
            s if s.contains("at") => instructions.insert(
                ss[0].to_string(),
                Instruction::At(
                    ss[3]
                        .split(',')
                        .map(|x| x.parse::<isize>().unwrap())
                        .tuples()
                        .nth(0)
                        .unwrap(),
                ),
            ),
            s if s.contains("from") => instructions.insert(
                ss[0].to_string(),
                Instruction::From(
                    ss[4].to_string(),
                    ss[2]
                        .split(',')
                        .map(|x| x.parse::<isize>().unwrap())
                        .tuples()
                        .nth(0)
                        .unwrap(),
                ),
            ),
            s if s.contains("between") => instructions.insert(
                ss[0].to_string(),
                Instruction::Between(ss[3].to_string(), ss[5].to_string()),
            ),
            _ => unreachable!(),
        };

        s = String::new();
    }

    let mut cache = BTreeMap::new();
    fn get(
        target: String,
        instructions: &BTreeMap<String, Instruction>,
        cache: &mut BTreeMap<String, (isize, isize)>,
    ) -> (isize, isize) {
        if let Some(x) = cache.get(&target).cloned() {
            return x;
        }

        return match &instructions[&target] {
            Instruction::At(p) => {
                cache.insert(target, p.clone());

                *p
            }
            Instruction::From(f, (x, y)) => {
                let (fx, fy) = get(f.to_string(), instructions, cache);
                let p = (fx + x, fy + y);
                cache.insert(target, p.clone());

                p
            }
            Instruction::Between(s0, s1) => {
                let (x0, y0) = get(s0.to_string(), instructions, cache);
                let (x1, y1) = get(s1.to_string(), instructions, cache);
                let p = ((x0 + x1) / 2, (y0 + y1) / 2);
                cache.insert(target, p.clone());

                p
            }
        };
    }

    let shovel = get("SHOVEL".to_string(), &instructions, &mut cache);
    println!("{},{}", shovel.0, shovel.1)
}
