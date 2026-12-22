use aoc2026::get_input;
use std::collections::HashMap;

// build count map
// sort, then retain top k
// O(n + n log n)
fn p1(input: String) {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for l in input.lines() {
        let val: u32 = l.parse().unwrap();
        let ct = counts.entry(val).or_insert(0);
        *ct += 1;
    }
    let mut counts_ordered = counts.iter().collect::<Vec<_>>();
    counts_ordered.sort_by(|(_, v1), (_, v2)| v2.cmp(v1));
    let res: u32 = counts_ordered[..3].iter().map(|(k, _)| *k).product();
    println!("Part 1: {res}");
}

fn p2(input: String) {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for l in input.lines() {
        let val: u32 = l.parse().unwrap();
        let ct = counts.entry(val).or_insert(0);
        *ct += 1;
    }
    let mut counts_ordered = counts.iter().collect::<Vec<_>>();
    counts_ordered.sort_by(|(_, v1), (_, v2)| v1.cmp(v2));
    let res: u32 = counts_ordered[..3].iter().map(|(k, _)| *k).product();
    println!("Part 2: {res}");
}

fn main() {
    p1(get_input(1, false));
    p2(get_input(1, false));
}
