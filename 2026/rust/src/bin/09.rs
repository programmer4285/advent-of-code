use std::fs;

fn connects_left(c: char) -> bool {
    matches!(c, 'J' | '7' | '-')
}

fn connects_right(c: char) -> bool {
    matches!(c, 'F' | 'L' | '-')
}

fn connects_top(c: char) -> bool {
    matches!(c, 'J' | 'L' | '|')
}

fn connects_bottom(c: char) -> bool {
    matches!(c, 'F' | '7' | '|')
}

fn build_traces(mat: &mut Vec<Vec<char>>) -> usize {
    let mut traces = 0;

    let r_max = mat.len() - 1;
    let c_max = mat[0].len() - 1;

    for r in 0..r_max + 1 {
        for c in 0..c_max + 1 {
            let trace = mat[r][c];

            if trace != '.' {
                continue;
            }

            // case 1: left/right connection
            if c > 0 && c < c_max && connects_left(mat[r][c + 1]) && connects_right(mat[r][c - 1]) {
                mat[r][c] = '-';
                traces += 1;
                continue;
            }

            // case 2: top/bottom connection
            if r > 0 && r < r_max && connects_top(mat[r + 1][c]) && connects_bottom(mat[r - 1][c]) {
                mat[r][c] = '|';
                traces += 1;
                continue;
            }

            // case 3: top/right connection
            if r > 0 && c < c_max && connects_bottom(mat[r - 1][c]) && connects_left(mat[r][c + 1])
            {
                mat[r][c] = 'L';
                traces += 1;
                continue;
            }

            // case 4: right/bottom connection
            if c < c_max && r < r_max && connects_left(mat[r][c + 1]) && connects_top(mat[r + 1][c])
            {
                mat[r][c] = 'F';
                traces += 1;
                continue;
            }

            // case 5: bottom/left connection
            if r < r_max && c > 0 && connects_top(mat[r + 1][c]) && connects_right(mat[r][c - 1]) {
                mat[r][c] = '7';
                traces += 1;
                continue;
            }

            // case 6: left/top connection
            if c > 0 && r > 0 && connects_right(mat[r][c - 1]) && connects_bottom(mat[r - 1][c]) {
                mat[r][c] = 'J';
                traces += 1;
                continue;
            }

            // case 7: top/right blocked
            if (r == 0 || (!connects_bottom(mat[r - 1][c]) && mat[r - 1][c] != '.'))
                && ((c == c_max) || (!connects_left(mat[r][c + 1]) && mat[r][c + 1] != '.'))
            {
                mat[r][c] = '7';
                traces += 1;
                continue;
            }

            // case 8: right/bottom blocked
            if (c == c_max || (!connects_left(mat[r][c + 1]) && mat[r][c + 1] != '.'))
                && (r == r_max || (!connects_top(mat[r + 1][c]) && mat[r + 1][c] != '.'))
            {
                mat[r][c] = 'J';
                traces += 1;
                continue;
            }

            // case 9: bottom/left blocked
            if (r == r_max || (!connects_top(mat[r + 1][c]) && mat[r + 1][c] != '.'))
                && (c == 0 || (!connects_right(mat[r][c - 1]) && mat[r][c - 1] != '.'))
            {
                mat[r][c] = 'L';
                traces += 1;
                continue;
            }

            // case 10: left/top blocked
            if (c == 0 || (!connects_right(mat[r][c - 1]) && mat[r][c - 1] != '.'))
                && (r == 0 || (!connects_bottom(mat[r - 1][c]) && mat[r - 1][c] != '.'))
            {
                mat[r][c] = 'F';
                traces += 1;
                continue;
            }

            // case 11: top/bottom connection/open, left/right blocked
            if r > 0
                && r < r_max
                && ((connects_bottom(mat[r - 1][c]) && mat[r + 1][c] == '.')
                    ^ (mat[r - 1][c] == '.' && connects_top(mat[r + 1][c])))
                && (c == 0 || (!connects_right(mat[r][c - 1]) && mat[r][c - 1] != '.'))
                && (c == c_max || (!connects_left(mat[r][c + 1]) && mat[r][c + 1] != '.'))
            {
                mat[r][c] = '|';
                traces += 1;
                continue;
            }

            // case 12: left/right connection/open, top/bottom/blocked
            if c > 0
                && c < c_max
                && ((connects_right(mat[r][c - 1]) && mat[r][c + 1] == '.')
                    ^ (mat[r][c - 1] == '.' && connects_left(mat[r][c + 1])))
                && (r == 0 || (!connects_bottom(mat[r - 1][c]) && mat[r - 1][c] != '.'))
                && (r == r_max || (!connects_top(mat[r + 1][c]) && mat[r + 1][c] != '.'))
            {
                mat[r][c] = '-';
                traces += 1;
                continue;
            }

            // case 13: left/right are blocked
            if (c == 0 || (!connects_right(mat[r][c - 1]) && mat[r][c - 1] != '.'))
                && (c == c_max || (!connects_left(mat[r][c + 1]) && mat[r][c + 1] != '.'))
            {
                mat[r][c] = '|';
                traces += 1;
                continue;
            }

            // case 14: top/bottom are blocked
            if (r == 0 || (!connects_bottom(mat[r - 1][c]) && mat[r - 1][c] != '.'))
                && (r == r_max || (!connects_top(mat[r + 1][c]) && mat[r + 1][c] != '.'))
            {
                mat[r][c] = '-';
                traces += 1;
                continue;
            }
        }
    }

    traces
}

fn microseconds(mat: Vec<Vec<char>>) -> usize {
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

fn print_mat(mat: Vec<Vec<char>>) {
    mat.iter().for_each(|row| {
        row.iter().for_each(|col| print!("{}", col));
        println!();
    });
}

pub fn main() {
    let input = fs::read_to_string("09.txt").unwrap();

    let mut mat = Vec::new();
    input.lines().for_each(|line| {
        let row: Vec<char> = line.chars().collect();
        mat.push(row);
    });

    loop {
        let traces = build_traces(&mut mat);
        if traces == 0 {
            break;
        }
    }

    // print_mat(mat);

    let ans = microseconds(mat);
    println!("p1: {}", ans);
}
