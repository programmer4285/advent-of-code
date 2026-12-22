use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

pub fn main() {
    let input = fs::read_to_string("06.txt").unwrap().trim().to_owned();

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

    // p2
    // 1. build matrix
    // 2. choose top left corner as origin
    // 3. find (c, r) of 1
    // 4. origin (x,y) = 47-c, 30-r
    // 5. if origin is the same for 1,2,3, find 2026
    // 6. otherwise rotate the matrix
}
