use std::fs;

use regex::Regex;

pub fn main() {
    let input = fs::read_to_string("11.txt").unwrap();

    let mut acc = 2026;

    let re = Regex::new(r"acc = (-?(?:acc|\d+)) (\+|-) (-?(?:acc|\d+))(?: if (-?(?:acc|\d+)) (>|<) (-?(?:acc|\d+)))?").unwrap();
    for ins in re.captures_iter(&input).map(|c| {
        c.iter()
            .filter(|group| group.is_some())
            .map(|group| group.unwrap().into())
            .collect::<Vec<&str>>()
    }) {
        let op = ins[2];
        let a: i64;
        let b: i64;

        if ins[1] == "acc" {
            a = acc;
            b = ins[3].parse().unwrap();
        } else {
            a = ins[1].parse().unwrap();
            b = acc;
        }

        let mut cond = true;

        if ins.len() > 4 {
            let comp = ins[5];
            let c: i64;
            let d: i64;
            if ins[4] == "acc" {
                c = acc;
                d = ins[6].parse().unwrap();
            } else {
                c = ins[6].parse().unwrap();
                d = acc;
            }

            if comp == ">" {
                cond = c > d;
            } else {
                cond = c < d;
            }
        }

        if cond {
            if op == "-" {
                acc = a - b;
            } else {
                acc = a + b;
            }
        }
    }

    println!("p1: {}", acc);
}
