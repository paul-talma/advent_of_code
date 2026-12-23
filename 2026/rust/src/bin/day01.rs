use aoc2026::TopK;
use std::collections::HashMap;
use utils::get_input;

// build count map
// insert into top-k min-heap
// O(n + n log k)
fn solution(input: String) {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for l in input.lines() {
        let val: u32 = l.parse().unwrap();
        let ct = counts.entry(val).or_insert(0);
        *ct += 1;
    }
    let k = 3;
    let mut topk = TopK::new(k, |(_, x): (u32, u32), (_, y)| x < y);
    let mut botk = TopK::new(k, |(_, x): (u32, u32), (_, y)| x > y);
    for ct in counts {
        topk.push(ct);
        botk.push(ct);
    }
    let res1 = topk.into_data().iter().fold(1, |a, (v, _)| a * *v);
    let res2 = botk.into_data().iter().fold(1, |a, (v, _)| a * *v);
    println!("Part 1: {res1}");
    println!("Part 2: {res2}");
}

fn main() {
    solution(get_input(1, false));
}
