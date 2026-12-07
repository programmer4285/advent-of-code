use std::fs;

pub fn main() {
    let input = fs::read_to_string("ex.txt").unwrap().trim().to_owned();

    let mut ans1 = 0;

    input.lines().for_each(|l| {
        let barcode: Vec<char> = l.chars().collect();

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
                ans1 += ins.len();
                break;
            }

            idx += 1;
        }

        if idx > barcode.len() {
            ans1 += idx - 1
        }

        println!("count: {}", ans1);
    });

    println!("p1: {}", ans1);
}
