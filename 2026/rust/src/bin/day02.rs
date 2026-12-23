use std::collections::HashMap;
use utils::get_input;

fn part1(input: &String) -> u32 {
    let mut distance = 0;
    let mut state = 0;
    let mut char_to_val: HashMap<char, i32> = HashMap::new();
    char_to_val.insert('r', 0);
    char_to_val.insert('o', 1);
    char_to_val.insert('y', 2);
    char_to_val.insert('g', 3);
    char_to_val.insert('b', 4);
    char_to_val.insert('v', 5);
    let moves = vec![6, 1, 2, 3, 4, 5];
    let mut v;
    for c in input.trim().chars() {
        v = char_to_val[&c];
        let mut id = v - state;
        id = if id < 0 { 6 + id } else { id };
        distance += moves[id as usize];
        state = v;
    }
    distance
}

fn part2(input: &String) -> u32 {
    let mut counts: HashMap<char, u32> = HashMap::new();
    for c in input.trim().chars() {
        let ct = counts.entry(c).or_insert(0);
        *ct += 1;
    }

    let mut out = Vec::new();
    for c in "rvbgyo".chars() {
        if let Some(ct) = counts.get(&c) {
            for _ in 0..*ct {
                out.push(c);
            }
        }
    }
    part1(&out.iter().collect())
}
fn main() {
    let input = get_input(2, false);
    let out1 = part1(&input);
    println!("part 1: {out1}");
    let out2 = part2(&input);
    println!("part 2: {out2}");
}
