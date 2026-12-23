use std::fs;

pub fn main() {
    let data = fs::read_to_string("08.txt").unwrap();
    let parts: Vec<&str> = data
        .lines()
        .map(|line| line.split(": ").collect::<Vec<&str>>()[1])
        .collect();

    let mut seed: Vec<char> = parts[0].chars().collect();
    let start: usize = parts[1].parse().unwrap();
    let len: usize = parts[2].parse().unwrap();

    let mut n = 0;
    while seed.len() < start + len {
        let mut chars = seed[n..n + n + 1].to_vec();
        chars.reverse();
        chars.iter().for_each(|c| seed.push(*c));

        n += 1;
    }

    let ans = seed[start - 1..start + len - 1]
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<String>>()
        .join("");

    println!("p1: {}", ans);
}
