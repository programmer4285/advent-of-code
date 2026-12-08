use std::{collections::HashSet, fs};

use regex::regex;

fn press_btn(btn: &str, num: &mut usize) {
    // [A]
    regex!(r"\[(\d+)\]").captures_iter(btn).for_each(|c| {
        let (_, [a]) = c.extract();

        let i: usize = a.parse().unwrap();
        *num = (*num * 10) + i;
    });

    // [*A]
    regex!(r"\[\*(\d+)\]").captures_iter(btn).for_each(|c| {
        let (_, [a]) = c.extract();

        let i: usize = a.parse().unwrap();
        *num *= i;
    });

    // [/A]
    regex!(r"\[\/(\d+)\]").captures_iter(btn).for_each(|c| {
        let (_, [a]) = c.extract();

        let i: usize = a.parse().unwrap();
        *num /= i;
    });

    // [A->B]
    regex!(r"\[(\d+)->(\d+)\]")
        .captures_iter(btn)
        .for_each(|c| {
            let (_, [a, b]) = c.extract();

            let s: &str = &num.to_string();
            *num = s.replace(a, b).parse().unwrap();
        });

    // [oct]
    if regex!(r"\[oct]").is_match(btn) {
        *num = format!("{num:o}").parse().unwrap();
    };

    // [bksp]
    if regex!(r"\[bksp]").is_match(btn) {
        *num /= 10;
    };
}

fn solve(num: usize, btns: &[&str], seen: &mut HashSet<usize>) {
    btns.iter().for_each(|b| {
        let mut m = num;
        press_btn(b, &mut m);

        if m >= 10000 {
            return;
        }

        if seen.contains(&m) {
            return;
        }

        seen.insert(m);
        solve(m, btns, seen);
    });
}

pub fn main() {
    let input = fs::read_to_string("05.txt").unwrap().trim().to_owned();

    let mut nums = HashSet::new();

    let btns: Vec<&str> = input.split(" ").collect();

    btns.iter().for_each(|b1| {
        btns.iter().for_each(|b2| {
            btns.iter().for_each(|b3| {
                let mut num = 0;
                press_btn(b1, &mut num);
                press_btn(b2, &mut num);
                press_btn(b3, &mut num);

                nums.insert(num);
            });
        });
    });

    println!("{}", nums.iter().sum::<usize>());

    let mut nums = HashSet::new();
    solve(0, &btns, &mut nums);

    println!("{}", nums.iter().sum::<usize>());
}
