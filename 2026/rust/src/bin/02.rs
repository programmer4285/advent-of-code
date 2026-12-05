use std::{collections::HashMap, fs};

fn dist(a: &str, b: &str) -> usize {
    let seq = "roygbv";

    let mut dist = 0;

    let mut idx = seq.find(a).unwrap();
    loop {
        dist += 1;
        idx += 1;
        if idx == seq.len() {
            idx = 0;
        }

        if &seq[idx..idx + 1] == b {
            break;
        }
    }

    dist
}

pub fn main() {
    let path = "r".to_owned() + fs::read_to_string("02.txt").unwrap().trim();

    let mut ans = 0;
    for i in 0..path.len() - 1 {
        ans += dist(&path[i..i + 1], &path[i + 1..i + 2]);
    }

    println!("p1: {}", ans);

    let mut counts: HashMap<char, usize> = HashMap::new();
    path.chars().for_each(|c| {
        let count = counts.get(&c).unwrap_or(&0);
        counts.insert(c, count + 1);
    });

    let seq = "rvbgyo";
    let mut path = String::new();
    seq.chars()
        .for_each(|c| path += &String::from(c).repeat(*counts.get(&c).unwrap_or(&0)));

    let mut ans = 0;
    for i in 0..path.len() - 1 {
        ans += dist(&path[i..i + 1], &path[i + 1..i + 2]);
    }

    println!("p2: {}", ans);
}
