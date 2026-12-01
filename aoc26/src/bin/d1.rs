use std::collections::HashMap;

fn main() {
    solve_pt1();
    solve_pt2();
}

aoc26::input!("d1");

fn solve_pt1() {
    let mut freqs: HashMap<u64, u64> = HashMap::new();

    for line in INPUT.lines() {
        let key: u64 = line.parse().unwrap();
        let entry = freqs.entry(key);
        let val = entry.or_insert(0);
        *val += 1;
    }

    let mut entries: Vec<_> = freqs.into_iter().collect();

    entries.sort_by_key(|t| t.1);
    let n = entries.len();
    assert!(n > 3);

    let result = entries[n - 1].0 * entries[n - 2].0 * entries[n - 3].0;

    println!("{result}");
}

fn solve_pt2() {
    let mut freqs: HashMap<u64, u64> = HashMap::new();

    for line in INPUT.lines() {
        let key: u64 = line.parse().unwrap();
        let entry = freqs.entry(key);
        let val = entry.or_insert(0);
        *val += 1;
    }

    let mut entries: Vec<_> = freqs.into_iter().collect();

    entries.sort_by_key(|t| t.1);
    let n = entries.len();
    assert!(n > 3);

    let result = entries[0].0 * entries[1].0 * entries[2].0;

    println!("{result}");
}
