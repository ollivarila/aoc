#![allow(clippy::needless_range_loop)]
use std::{collections::HashSet, vec};

fn main() {
    solve_pt1();
    solve_pt2();
}

aoc26::input!("d3");

fn solve_pt1() {
    let grid = {
        let mut acc = vec![];
        for line in INPUT.lines() {
            let mut row = Vec::with_capacity(line.len());
            for c in line.chars() {
                assert_ne!(c, '\n');
                row.push(c);
            }
            acc.push(row);
        }

        acc
    };

    // grid[row][col]
    let rows = grid.len();
    let cols = grid[0].len();
    assert_eq!(rows, cols);

    let max = rows;

    let check = |row: usize, col: usize| {
        let mut count = 0;
        let mut side_len = 2;
        while side_len + row <= max && side_len + col <= max {
            let is_square = grid[row][col] == '#'
                && grid[row + side_len - 1][col] == '#'
                && grid[row][col + side_len - 1] == '#'
                && grid[row + side_len - 1][col + side_len - 1] == '#';

            count += is_square as usize;
            side_len += 1;
        }

        count
    };

    // grid[row][col]
    let rows = grid.len();
    let cols = grid[0].len();
    assert_eq!(rows, cols);

    let mut count = 0;

    for row in 0..rows {
        for col in 0..cols {
            count += check(row, col);
        }
    }

    println!("{count}");
}

type Point = (i64, i64);

fn solve_pt2() {
    let input = "....#..
.......
#......
.......
......#
.......
..#....";
    let input = "#######
#######
#######
#######
#######
#######
#######";
    let input = INPUT;

    let grid = {
        let mut acc = vec![];
        for line in input.lines() {
            let mut row = Vec::with_capacity(line.len());
            for c in line.chars() {
                assert_ne!(c, '\n');
                row.push(c);
            }
            acc.push(row);
        }

        acc
    };

    let rows = grid.len();
    let cols = grid[0].len();
    assert_eq!(rows, cols);

    let mut points: HashSet<Point> = HashSet::new();

    for row in 0..rows {
        for col in 0..cols {
            if grid[row][col] == '#' {
                points.insert((col as i64, row as i64));
            }
        }
    }

    let mut count = 0;

    for a in points.iter() {
        for b in points.iter() {
            if a == b {
                continue;
            }

            let v = (b.0 - a.0, b.1 - a.1);
            let (dx, dy) = (-v.0, v.1);

            let c = (b.0 + dy, b.1 + dx);
            let d = (a.0 + dy, a.1 + dx);

            if points.contains(&c) && points.contains(&d) {
                count += 1;
            }
        }
    }

    let count = count / 4;

    println!("{count}");
}
