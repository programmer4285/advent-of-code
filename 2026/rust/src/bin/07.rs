use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

use regex::regex;

#[derive(Debug)]
struct Var {
    id: String, // id of a location, i.e. "X"
    a: f64,     // the id's coefficient for some equation
}

// Represents a linear equation, i.e. ax + by = c
struct Equation {
    vars: Vec<Var>,
    cx: f64,
    cy: f64,
}

fn build_mat(header: &[&str], equations: &[Equation]) -> Vec<Vec<f64>> {
    equations
        .iter()
        .map(|eq| {
            let mut row: Vec<f64> = header
                .iter()
                .map(|id| {
                    let found: Vec<&Var> =
                        eq.vars.iter().filter(|v| v.id == *id.to_string()).collect();
                    if found.len() > 1 {
                        panic!("found more than one for id={}, found={:?}", id, found);
                    }

                    if !found.is_empty() { found[0].a } else { 0.0 }
                })
                .collect();

            row.push(eq.cx);
            row.push(eq.cy);

            row
        })
        .collect()
}

// https://cp-algorithms.com/linear_algebra/linear-system-gauss.html
fn gauss(a: &mut [Vec<f64>]) -> Vec<usize> {
    let eps = 1e-9;

    let n = a.len();
    let m = a[0].len();

    let mut row = 0;
    let mut col = 0;

    let mut pivots: Vec<usize> = vec![0; m - 2];
    while row < n && col < m - 2 {
        let mut i_max = row;
        for i in row..n {
            if a[i][col].abs() > a[i_max][col].abs() {
                i_max = i;
            }
        }

        if a[i_max][col].abs() < eps {
            col += 1;
            continue;
        }

        for j in col..m {
            let prev = a[i_max][j];
            a[i_max][j] = a[row][j];
            a[row][j] = prev;
        }

        pivots[col] = row;

        for i in 0..n {
            if i == row {
                continue;
            }

            let f: f64 = a[i][col] / a[row][col];
            for j in col..m {
                a[i][j] -= a[row][j] * f;
            }
        }

        row += 1;
        col += 1;
    }

    pivots
}

fn p1(input: &str) {
    let mut instructions: VecDeque<&str> = input.trim().lines().collect();

    let mut coords = HashMap::new();

    loop {
        if let Some((x, y)) = coords.get("SHOVEL") {
            println!("p1: {},{}", x, y);
            break;
        }

        let ins = instructions.pop_front().unwrap();

        if let Some(cap) = regex!(r"(\w+) is at (-?\d+),(-?\d+)").captures(ins) {
            let (_, [key, x_str, y_str]) = cap.extract();

            let x: i32 = x_str.parse().unwrap();
            let y: i32 = y_str.parse().unwrap();

            coords.insert(key, (x, y));

            continue;
        }

        if let Some(cap) = regex!(r"(\w+) is ([-+]\d+),([-+]\d+) from (\w+)").captures(ins) {
            let (_, [a, dx_str, dy_str, b]) = cap.extract();

            let dx: i32 = dx_str.parse().unwrap();
            let dy: i32 = dy_str.parse().unwrap();

            if let Some((x, y)) = coords.get(b) {
                coords.insert(a, (x + dx, y + dy));
                continue;
            }
        }

        if let Some(cap) = regex!(r"(\w+) is between (\w+) and (\w+)").captures(ins) {
            let (_, [a, b, c]) = cap.extract();

            if let Some((xb, yb)) = coords.get(b)
                && let Some((xc, yc)) = coords.get(c)
            {
                coords.insert(a, ((xb + xc) / 2, (yb + yc) / 2));
                continue;
            }
        }

        instructions.push_back(ins);
    }
}

fn p2(input: &str) -> (f64, f64) {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut equations: Vec<Equation> = Vec::new();
    let instructions: Vec<&str> = input.trim().lines().collect();

    instructions.iter().for_each(|ins| {
        // i is dx,dy from j
        // xi - xj = dx, yi - yj = dx
        if let Some(cap) = regex!(r"(\w+) is ([-+]\d+),([-+]\d+) from (\w+)").captures(ins) {
            let (_, [i, dx_str, dy_str, j]) = cap.extract();

            let dx: f64 = dx_str.parse().unwrap();
            let dy: f64 = dy_str.parse().unwrap();

            equations.push(Equation {
                vars: vec![
                    Var {
                        id: i.to_string(),
                        a: 1.0,
                    },
                    Var {
                        id: j.to_string(),
                        a: -1.0,
                    },
                ],
                cx: dx,
                cy: dy,
            });

            seen.insert(i);
            seen.insert(j);
        }

        // i is between j and k
        // xj + xk - 2xi = 0, yj + yk - 2yi = 0
        if let Some(cap) = regex!(r"(\w+) is between (\w+) and (\w+)").captures(ins) {
            let (_, [i, j, k]) = cap.extract();

            equations.push(Equation {
                vars: vec![
                    Var {
                        id: j.to_string(),
                        a: 1.0,
                    },
                    Var {
                        id: k.to_string(),
                        a: 1.0,
                    },
                    Var {
                        id: i.to_string(),
                        a: -2.0,
                    },
                ],
                cx: 0.0,
                cy: 0.0,
            });

            seen.insert(i);
            seen.insert(j);
            seen.insert(k);
        }

        // i is at x,y
        // xi = x, xy = y
        if let Some(cap) = regex!(r"(\w+) is at (-?\d+),(-?\d+)").captures(ins) {
            let (_, [i, x_str, y_str]) = cap.extract();

            let x: f64 = x_str.parse().unwrap();
            let y: f64 = y_str.parse().unwrap();

            equations.push(Equation {
                vars: vec![Var {
                    id: i.to_string(),
                    a: 1.0,
                }],
                cx: x,
                cy: y,
            });
        }
    });

    let mut header: Vec<&str> = seen.iter().copied().collect();
    header.sort();

    let mut mat = build_mat(&header, &equations);
    let pivots = gauss(&mut mat);

    let mut idx_to_id = HashMap::new();

    let mut x = -1.0;
    let mut y = -1.0;
    header.iter().enumerate().for_each(|(idx, id)| {
        idx_to_id.insert(idx, *id);

        if *id == "X" {
            let row = &mat[pivots[idx]];

            let max = row.len() - 1;

            x = row[max - 1] / row[max - 2];
            y = row[max] / row[max - 2];
        }
    });

    let ans = (x, y);
    println!("p2: {:?}", ans);

    ans
}

pub fn main() {
    let input = fs::read_to_string("07.txt").unwrap();
    p1(&input);
    p2(&input);
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"A is at 0,0
B is +50,-100 from A
X is between A and B"#;

    #[test]
    fn part2() {
        assert_eq!(p2(INPUT), (25.0, -50.0),)
    }
}
