use std::{collections::HashSet, fs, time::Instant};

fn points_left(c: char) -> bool {
    matches!(c, 'J' | '7' | '-')
}

fn points_right(c: char) -> bool {
    matches!(c, 'F' | 'L' | '-')
}

fn points_up(c: char) -> bool {
    matches!(c, 'J' | 'L' | '|')
}

fn points_down(c: char) -> bool {
    matches!(c, 'F' | '7' | '|')
}

fn find_candidates(mat: &[Vec<char>], r: usize, c: usize) -> Vec<char> {
    let mut candidates = Vec::new();

    let max = mat.len() - 1;
    if r > 0
        && (points_down(mat[r - 1][c]) || mat[r - 1][c] == '.')
        && r < max
        && (points_up(mat[r + 1][c]) || mat[r + 1][c] == '.')
        && (c == 0 || !points_right(mat[r][c - 1]))
        && (c == max || !points_left(mat[r][c + 1]))
    {
        candidates.push('|');
    }

    if c > 0
        && (points_right(mat[r][c - 1]) || mat[r][c - 1] == '.')
        && c < max
        && (points_left(mat[r][c + 1]) || mat[r][c + 1] == '.')
        && (r == 0 || !points_down(mat[r - 1][c]))
        && (r == max || !points_up(mat[r + 1][c]))
    {
        candidates.push('-');
    }

    if (r == 0 || !points_down(mat[r - 1][c]))
        && r < max
        && (points_up(mat[r + 1][c]) || mat[r + 1][c] == '.')
        && (c == 0 || !points_right(mat[r][c - 1]))
        && c < max
        && (points_left(mat[r][c + 1]) || mat[r][c + 1] == '.')
    {
        candidates.push('F');
    }

    if (r == 0 || !points_down(mat[r - 1][c]))
        && r < max
        && (points_up(mat[r + 1][c]) || mat[r + 1][c] == '.')
        && c > 0
        && (points_right(mat[r][c - 1]) || mat[r][c - 1] == '.')
        && (c == max || !points_left(mat[r][c + 1]))
    {
        candidates.push('7');
    }

    if r > 0
        && (points_down(mat[r - 1][c]) || mat[r - 1][c] == '.')
        && (r == max || !points_up(mat[r + 1][c]))
        && c > 0
        && (points_right(mat[r][c - 1]) || mat[r][c - 1] == '.')
        && (c == max || !points_left(mat[r][c + 1]))
    {
        candidates.push('J')
    }

    if r > 0
        && (points_down(mat[r - 1][c]) || mat[r - 1][c] == '.')
        && (r == max || !points_up(mat[r + 1][c]))
        && (c == 0 || !points_right(mat[r][c - 1]))
        && c < max
        && (points_left(mat[r][c + 1]) || mat[r][c + 1] == '.')
    {
        candidates.push('L')
    }

    candidates
}

fn next(mat: &[Vec<char>], r: usize, c: usize) -> Vec<(usize, usize)> {
    let mut opts = Vec::new();

    let max = mat.len() - 1;

    let ch = mat[r][c];
    if points_left(ch) && c > 0 && (points_right(mat[r][c - 1]) || mat[r][c - 1] == '.') {
        opts.push((r, c - 1));
    }

    if points_right(ch) && c < max && (points_left(mat[r][c + 1]) || mat[r][c + 1] == '.') {
        opts.push((r, c + 1));
    }

    if points_up(ch) && r > 0 && (points_down(mat[r - 1][c]) || mat[r - 1][c] == '.') {
        opts.push((r - 1, c));
    }

    if points_down(ch) && r < max && (points_up(mat[r + 1][c]) || mat[r + 1][c] == '.') {
        opts.push((r + 1, c));
    }

    opts
}

fn find_bad_loop(mat: &[Vec<char>], r: usize, c: usize, ch: char) -> bool {
    let obstructions: usize = mat
        .iter()
        .map(|row| row.iter().filter(|ch| **ch == '#').count())
        .sum();
    let loop_len = mat.len() * mat.len() - obstructions;
    let mut is_bad = false;

    let mut mat = mat.to_owned();
    mat[r][c] = ch;

    let mut r = r;
    let mut c = c;

    let mut seen = HashSet::new();
    loop {
        seen.insert((r, c));

        if mat[r][c] == '.' {
            let candidates = find_candidates(&mat, r, c);
            if candidates.len() == 1 {
                mat[r][c] = candidates[0];
            } else {
                break;
            }
        }

        let opts = next(&mat, r, c);
        if let Some((r_new, c_new)) = opts.iter().copied().find(|opt| !seen.contains(opt)) {
            r = r_new;
            c = c_new;
            continue;
        } else if seen.len() == loop_len {
            break;
        } else {
            is_bad = true;
            break;
        }
    }

    is_bad
}

fn repair_traces(mat: &mut [Vec<char>], p2: bool) {
    let max = mat.len() - 1;

    loop {
        let mut traces = 0;

        for r in 0..max + 1 {
            for c in 0..max + 1 {
                let trace = mat[r][c];

                if trace != '.' {
                    continue;
                }

                let candidates = find_candidates(mat, r, c);
                if candidates.len() == 1 {
                    mat[r][c] = candidates[0];
                    traces += 1;
                } else if p2 && candidates.len() == 2 {
                    let loop1 = find_bad_loop(mat, r, c, candidates[0]);
                    let loop2 = find_bad_loop(mat, r, c, candidates[1]);

                    if !loop1 && loop2 {
                        mat[r][c] = candidates[0];
                        traces += 1;
                    } else if loop1 && !loop2 {
                        mat[r][c] = candidates[1];
                        traces += 1;
                    }
                }
            }
        }

        if traces == 0 {
            break;
        }
    }
}

fn microseconds(mat: &[Vec<char>]) -> usize {
    let mut ms = 0;

    for r in 0..mat.len() {
        for c in 0..mat[0].len() {
            let pos_f = 1 + r + (c * 1000);
            match mat[r][c] {
                '|' => ms += 2 * pos_f,
                '-' => ms += 3 * pos_f,
                'F' => ms += 5 * pos_f,
                '7' => ms += 7 * pos_f,
                'L' => ms += 11 * pos_f,
                'J' => ms += 13 * pos_f,
                _ => (),
            }
        }
    }

    ms
}

fn print_mat(mat: &[Vec<char>]) {
    mat.iter().for_each(|row| {
        row.iter().for_each(|col| print!("{}", col));
        println!();
    });

    println!();
}

pub fn main() {
    let start = Instant::now();

    let input = fs::read_to_string("09.txt").unwrap();

    let mut mat = Vec::new();
    input.lines().for_each(|line| {
        let row: Vec<char> = line.chars().collect();
        mat.push(row);
    });

    repair_traces(&mut mat, false);
    println!("p1: {}", microseconds(&mat));

    repair_traces(&mut mat, true);
    println!("p2: {}", microseconds(&mat));

    println!("took={:?}", start.elapsed());
}
