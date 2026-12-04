use std::{collections::HashMap, fs::read_to_string};

pub fn main() {
    let ids: Vec<i32> = read_to_string("01.txt")
        .unwrap()
        .lines()
        .map(|s| s.parse().unwrap())
        .collect();

    let mut counts: HashMap<i32, i32> = HashMap::new();
    ids.iter().for_each(|id| {
        let count = counts.get(id).unwrap_or(&0);
        counts.insert(*id, count + 1);
    });

    let mut v: Vec<(&i32, &i32)> = counts.iter().collect();
    v.sort_by_key(|(_id, count)| **count);

    let ans = v[0].0 * v[1].0 * v[2].0;
    println!("p2: {}", ans);

    v.reverse();

    let ans = v[0].0 * v[1].0 * v[2].0;
    println!("p1: {}", ans);
}
