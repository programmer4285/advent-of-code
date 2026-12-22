use std::{
    collections::{HashMap, VecDeque},
    fs,
};

use regex::regex;

pub fn main() {
    let data = fs::read_to_string("07.txt").unwrap();
    let mut instructions: VecDeque<&str> = data.trim().lines().collect();

    let mut coords = HashMap::new();

    loop {
        if let Some((x, y)) = coords.get("SHOVEL") {
            println!("p1: {},{}", x, y);
            break;
        }

        let ins = instructions.pop_front().unwrap();

        let re = regex!(r"(\w+) is at (-?\d+),(-?\d+)");
        if let Some(cap) = re.captures(ins) {
            let (_, [key, x_str, y_str]) = cap.extract();

            let x: i32 = x_str.parse().unwrap();
            let y: i32 = y_str.parse().unwrap();

            coords.insert(key, (x, y));

            continue;
        }

        let re = regex!(r"(\w+) is ([-+]\d+),([-+]\d+) from (\w+)");
        if let Some(cap) = re.captures(ins) {
            let (_, [a, dx_str, dy_str, b]) = cap.extract();

            let dx: i32 = dx_str.parse().unwrap();
            let dy: i32 = dy_str.parse().unwrap();

            if let Some((x, y)) = coords.get(b) {
                coords.insert(a, (x + dx, y + dy));
                continue;
            }
        }

        let re = regex!(r"(\w+) is between (\w+) and (\w+)");
        if let Some(cap) = re.captures(ins) {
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
