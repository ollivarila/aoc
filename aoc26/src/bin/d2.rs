use std::collections::HashMap;

fn main() {
    solve_pt1();
    solve_pt2();
}

aoc26::input!("d2");

fn solve_pt1() {
    let mut iter = ['r', 'o', 'y', 'g', 'b', 'v']
        .into_iter()
        .cycle()
        .enumerate()
        .skip(1);

    let mut distance = 0;
    for c in INPUT.trim().chars() {
        loop {
            let (d, b) = iter.next().unwrap();
            distance = d;

            if c == b {
                break;
            }
        }
    }

    println!("{distance}");
}

fn solve_pt2() {
    let mut iter = ['r', 'o', 'y', 'g', 'b', 'v']
        .into_iter()
        .cycle()
        .enumerate()
        .skip(1);

    let mut freqs: HashMap<char, usize> = HashMap::new();

    for c in INPUT.trim().chars() {
        freqs.entry(c).and_modify(|n| *n += 1).or_insert(1);
    }

    let mut distance = 0;
    let mut cur = 'r';

    while freqs.values().sum::<usize>() > 0 {
        let target;

        let mut cs = ['r', 'o', 'y', 'g', 'b', 'v']
            .iter()
            .rev()
            .cycle()
            .skip_while(|c| **c != cur);

        loop {
            let c = cs.next().unwrap();
            if freqs.get(c).is_some_and(|n| *n > 0) {
                target = Some(*c);
                freqs.entry(*c).and_modify(|n| *n -= 1);
                break;
            }
        }

        let target = target.unwrap();

        loop {
            let (d, c) = iter.next().unwrap();
            distance = d;
            cur = c;

            if c == target {
                break;
            }
        }
    }

    println!("{distance}");
}
