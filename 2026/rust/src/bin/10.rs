use std::{
    collections::{HashSet, VecDeque},
    fs,
};

fn print_mat(mat: &[Vec<char>]) {
    mat.iter().for_each(|row| {
        row.iter().for_each(|col| print!("{}", col));
        println!();
    });
}

fn find_coords(mat: &[Vec<char>], ch: char) -> Vec<(usize, usize)> {
    let mut coords = Vec::new();

    for r in 0..mat.len() {
        for c in 0..mat[0].len() {
            if mat[r][c] == ch {
                coords.push((r, c));
            }
        }
    }

    coords
}

fn bfs(mat: &[Vec<char>], robot: (usize, usize)) -> usize {
    let r_max = mat.len() - 1;
    let c_max = mat[0].len() - 1;

    let mut seen = HashSet::from([robot]);
    let mut q = VecDeque::from([(robot, 0)]);
    while let Some(((r, c), dist)) = q.pop_front() {
        if mat[r][c] == 'S' {
            return dist;
        }

        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .for_each(|(dr, dc)| {
                let (Some(r_new), Some(c_new)) =
                    (r.checked_add_signed(*dr), c.checked_add_signed(*dc))
                else {
                    return;
                };

                if r_new <= r_max
                    && c_new <= c_max
                    && mat[r_new][c_new] != '#'
                    && !seen.contains(&(r_new, c_new))
                {
                    q.push_back(((r_new, c_new), dist + 1));
                    seen.insert((r_new, c_new));
                }
            });
    }

    panic!("no station found for robot: {:?}", robot);
}

pub fn main() {
    let input = fs::read_to_string("10.txt").unwrap();

    let mut regions: Vec<Vec<Vec<char>>> = Vec::new();

    let mut region: Vec<Vec<char>> = Vec::new();
    input.lines().for_each(|line| {
        if line.is_empty() {
            regions.push(region.clone());
            region = Vec::new();
            return;
        }

        region.push(line.chars().collect());
    });

    regions.push(region.clone());

    let ans: usize = regions
        .iter()
        .map(|region| {
            find_coords(region, '@')
                .iter()
                .map(|robot| bfs(region, *robot))
                .sum::<usize>()
        })
        .product();

    println!("{}", ans);
}
