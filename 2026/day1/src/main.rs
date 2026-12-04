use std::collections::HashMap;

use std::fs;

// part 2
fn main() {
    let ids = parse();
    let mut id_map = HashMap::new();

    for id in ids {
        let curr = id_map.entry(id).or_insert(0);
        *curr += 1;
    }

    let mut ids_sorted: Vec<_> = id_map.iter().collect();

    ids_sorted.sort_by(|a, b| a.1.cmp(b.1));

    let mut ans = 1;

    for (id, _count) in ids_sorted.iter().take(3) {
        let id_num: i32 = id.parse().unwrap();
        ans *= id_num;
    }

    println!("{}", ans);
}

fn part1() {
    let ids = parse();
    let mut id_map = HashMap::new();

    for id in ids {
        let curr = id_map.entry(id).or_insert(0);
        *curr += 1;
    }

    let mut ids_sorted: Vec<_> = id_map.iter().collect();

    ids_sorted.sort_by(|a, b| b.1.cmp(a.1));

    let mut ans = 1;

    for (id, _count) in ids_sorted.iter().take(3) {
        let id_num: i32 = id.parse().unwrap();
        ans *= id_num;
    }

    println!("{}", ans);
}

fn parse() -> Vec<String> {
    let contents =
        fs::read_to_string("day1_input").expect("Should have been able to read the file");

    contents
        .lines()
        .map(|s| s.to_string())
        .collect()
}
