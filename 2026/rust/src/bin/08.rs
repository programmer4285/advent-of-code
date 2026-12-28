use std::fs;

fn calc_n_and_len(seed_len: usize, min_len: usize) -> (usize, usize) {
    let mut n = 0;
    let mut len = seed_len;
    while len < min_len {
        n += 1;
        len += n;
    }

    (n, len)
}

fn solve(seed: &[char], pw_start: usize, pw_len: usize) -> String {
    let mut password: Vec<char> = Vec::new();

    for i in pw_start..pw_start + pw_len {
        let mut idx = i;
        while idx > seed.len() {
            let (n, string_len) = calc_n_and_len(seed.len(), idx);

            idx = 2 * n + string_len - n - idx;
        }

        password.push(seed[idx - 1]);
    }

    password
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<String>>()
        .join("")
}

pub fn main() {
    let data = fs::read_to_string("08.txt").unwrap();
    let parts: Vec<&str> = data
        .lines()
        .map(|line| line.split(": ").collect::<Vec<&str>>()[1])
        .collect();

    let seed: Vec<char> = parts[0].chars().collect();
    let pw_start: usize = parts[1].parse().unwrap();
    let pw_len: usize = parts[2].parse().unwrap();

    let ans = solve(&seed, pw_start, pw_len);
    println!("p1: {}", ans);

    let ans = solve(&seed, pw_start + 100000000000000, pw_len);
    println!("p2: {}", ans);
}
