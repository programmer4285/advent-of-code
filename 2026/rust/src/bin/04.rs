use std::fs;

fn find_ins(barcode: &[char]) -> usize {
    let mut idx = 1;
    while idx <= barcode.len() {
        let mut ins = barcode[0..idx].to_owned();
        let l = ins.len();

        let mut found = true;
        for i in l - 1..barcode.len() {
            if ins[i % l] == '?' {
                ins[i % l] = barcode[i];
            }

            if ins[i % ins.len()] != barcode[i] && barcode[i] != '?' {
                found = false;
                break;
            }
        }

        if found {
            return ins.len();
        }

        idx += 1;
    }

    barcode.len()
}

pub fn main() {
    let input = fs::read_to_string("04.txt").unwrap().trim().to_owned();

    let mut ans1 = 0;

    input.lines().for_each(|l| {
        let barcode: Vec<char> = l.chars().collect();
        ans1 += find_ins(&barcode);
    });

    let barcode: Vec<char> = input
        .lines()
        .collect::<Vec<&str>>()
        .join("")
        .chars()
        .collect();

    let ans2 = find_ins(&barcode);

    println!("p1: {}", ans1);
    println!("p2: {}", ans2);
}
