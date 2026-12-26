use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

fn print_mat(mat: &[Vec<usize>]) {
    mat.iter().for_each(|row| {
        row.iter().for_each(|col| print!("{}", col));
        println!();
    });
}

fn find_coords(mat: &[Vec<usize>], id: usize) -> (isize, isize) {
    let mut coords = (0, 0);
    let mut found = false;
    mat.iter().enumerate().for_each(|(r, row)| {
        row.iter().enumerate().for_each(|(c, actual)| {
            if *actual == id {
                coords = (r as isize, c as isize);
                found = true;
            }
        });
    });

    if !found {
        panic!("did not find coords for id: {}", id);
    }

    coords
}

pub fn main() {
    let input = fs::read_to_string("06.txt").unwrap().trim().to_owned();
    // let input = fs::read_to_string("ex.txt").unwrap().trim().to_owned();

    let mut nodes: HashMap<usize, HashSet<usize>> = HashMap::new();
    input.lines().for_each(|l| {
        let parts: Vec<&str> = l.split('-').collect();
        let id: usize = parts[0].parse().unwrap();
        let edges: HashSet<usize> = parts[1].split(',').map(|n| n.parse().unwrap()).collect();

        nodes
            .entry(id)
            .and_modify(|val| val.extend(edges.clone()))
            .or_insert(edges.clone());

        edges.iter().for_each(|e| {
            nodes
                .entry(*e)
                .and_modify(|val| {
                    val.insert(id);
                })
                .or_insert(HashSet::from([id]));
        });
    });

    let dist = nodes.len().isqrt() - 1;

    let ans1 = nodes
        .iter()
        .filter(|(_, edges)| edges.len() == 2)
        .map(|(id, _)| {
            let mut result = HashSet::new();

            let mut seen = HashSet::from([id]);

            let mut q = VecDeque::from([(id, 0)]);
            while let Some((cur, d)) = q.pop_front() {
                if d == dist {
                    result.insert(cur);
                    continue;
                }

                nodes.get(cur).unwrap().iter().for_each(|e| {
                    if seen.contains(e) {
                        return;
                    }

                    q.push_back((e, d + 1));
                    seen.insert(e);
                });
            }

            result
        })
        .reduce(|acc, e| acc.intersection(&e).copied().collect())
        .unwrap();

    println!("p1: {:?}", ans1);

    let corners = nodes
        .iter()
        .filter(|(_, edges)| edges.len() == 2)
        .map(|(k, _)| k)
        .collect::<Vec<&usize>>();

    let top_left = corners[0];
    let max = nodes.len().isqrt();
    let mut mat: Vec<Vec<usize>> = Vec::new();

    let mut seen = HashSet::new();
    for r in 0..max {
        let mut row: Vec<usize> = Vec::new();
        for c in 0..max {
            if c == 0 && r == 0 {
                row.push(*top_left);
                seen.insert(*top_left);
                continue;
            }

            // Anchor the prev node to the left if available, otherwise use the top.
            let prev = if c > 0 { row[c - 1] } else { mat[r - 1][0] };

            // Corners will only have 2 neighbors, edges will have 3, and every
            // other node will have 4.
            let neighbors = if (r == 0 && c == max - 1)
                || (r == max - 1 && c == 0)
                || (r == max - 1 && c == max - 1)
            {
                2
            } else if r == 0 || r == max - 1 || c == 0 || c == max - 1 {
                3
            } else {
                4
            };

            let next = nodes
                .iter()
                .filter(|(k, edges)| {
                    edges.len() == neighbors
                        && edges.contains(&prev)
                        && (r == 0 || edges.contains(&mat[r - 1][c]))
                        && !seen.contains(k)
                })
                .collect::<Vec<(&usize, &HashSet<usize>)>>()[0]
                .0;

            row.push(*next);
            seen.insert(*next);
        }

        mat.push(row);
    }

    for _ in 0..2 {
        for _ in 0..4 {
            let one = find_coords(&mat, 1);
            let two = find_coords(&mat, 2);
            let three = find_coords(&mat, 3);

            let one_origin = (30 - one.0, 47 - one.1);
            let two_origin = (59 - two.0, 29 - two.1);
            let three_origin = (35 - three.0, 56 - three.1);

            if one_origin == two_origin && two_origin == three_origin {
                let light = find_coords(&mat, 2026);
                println!("p2: {},{}", one_origin.1 + light.1, one_origin.0 + light.0);
            }

            // Rotate the matrix 90 deg
            for r in 0..max {
                for c in r + 1..max {
                    let prev = mat[r][c];
                    mat[r][c] = mat[c][r];
                    mat[c][r] = prev;
                }
            }
            mat.iter_mut().for_each(|row| row.reverse());
        }

        // Flip matrix vertically
        mat.iter_mut().for_each(|row| row.reverse());
    }
}
