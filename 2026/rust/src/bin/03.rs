use std::fs;

#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq)]
struct Point {
    x: isize,
    y: isize,
}

pub fn main() {
    let input = fs::read_to_string("ex.txt").unwrap().trim().to_owned();

    let map: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();

    let mut trees = Vec::new();
    map.iter().enumerate().for_each(|(y, row)| {
        row.iter().enumerate().for_each(|(x, c)| {
            if c == &'#' {
                trees.push(Point {
                    x: x as isize,
                    y: y as isize,
                })
            }
        })
    });

    let MAX = map.len() as isize;

    let mut ans1 = 0;
    let mut ans2 = 0;
    for i in 0..trees.len() {
        for j in i + 1..trees.len() {
            let p1 = trees[i];
            let p2 = trees[j];

            // search for the edge with a postive x/y direction
            if p2.x < p1.x || p2.y < p1.y {
                continue;
            }

            let dx = p2.x - p1.x;
            let dy = p2.y - p1.y;

            if p1.x - dy >= 0
                && p1.y + dx < MAX
                && map[(p1.y + dx) as usize][(p1.x - dy) as usize] == '#'
                && p2.x - dy >= 0
                && p2.y + dx < MAX
                && map[(p2.y + dx) as usize][(p2.x - dy) as usize] == '#'
            {
                ans2 += 1;

                if p1.y == p2.y && p1.x == p1.x - dy {
                    ans1 += 1;
                    ans2 -= 1; // perfect squares are counted twice
                }
            }
        }
    }

    println!("p1: {}", ans1);
    println!("p2: {}", ans2);
}
