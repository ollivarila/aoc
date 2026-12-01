use crate::Solution;

const INPUT: &str = include_str!("../inputs/day5_input.txt");

pub struct Part1;
pub struct Part2;

impl Solution for Part1 {
    const FOR: &'static str = "Day 5 part 1";
    const INPUT: &'static str = INPUT;
    type SolutionOutput = u64;
    fn solution(&self, input: &str) -> Self::SolutionOutput {
        todo!()
    }
}

impl Solution for Part2 {
    const FOR: &'static str = "Day 5 part 2";
    const INPUT: &'static str = INPUT;
    type SolutionOutput = u64;
    fn solution(&self, input: &str) -> Self::SolutionOutput {
        todo!()
    }
}

#[cfg(test)]
mod should {

    use super::*;
    const EXAMPLE: &str = "47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47";

    #[test]
    fn compute_part1_example() {
        let output = Part1.solution(EXAMPLE);
        assert_eq!(output, 143);
    }

    #[test]
    #[ignore]
    fn compute_part2_example() {
        let output = Part2.solution(EXAMPLE);
        assert_eq!(output, todo!());
    }
}
