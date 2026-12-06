use std::fs;

pub fn main() {
    let input = fs::read_to_string("03.txt").unwrap().trim().to_owned();

    let mut ans = 0;

    let rows: Vec<&str> = input.lines().collect();

    let mut trees: Vec<Vec<(usize, usize)>> = Vec::new();
    for y in 0..rows.len() {
        trees.push(Vec::new());
        for x in 0..rows[y].len() {
            if &rows[y][x..x + 1] == "#" {
                trees[y].push((x, y));
            }
        }
    }

    for i in 0..trees.len() - 1 {
        if trees[i].is_empty() {
            continue;
        }

        for j in 0..trees[i].len() - 1 {
            let (x1, _) = trees[i][j];
            for k in j + 1..trees[i].len() {
                let (x2, _) = trees[i][k];

                let y = x2 - x1 + i;
                if y >= trees.len() {
                    continue;
                }

                let mut found = 0;
                trees[y].iter().for_each(|(x, _)| {
                    if x == &x1 {
                        found += 1
                    }
                    if x == &x2 {
                        found += 1
                    }
                });

                if found == 2 {
                    ans += 1;
                }
            }
        }
    }

    println!("p1: {}", ans);
}
