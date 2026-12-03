use advent_of_code_2026::solve;
use itertools::Itertools;

fn parse_input(input: &str) -> Vec<i32> {
    input
        .split_terminator("\n")
        .map(|l| l.parse::<i32>().unwrap())
        .collect_vec()
}

fn part_1(input: &[i32]) -> i32 {
    input
        .iter()
        .counts()
        .iter()
        .k_largest_by(3, |(_, a), (_, b)| a.cmp(b))
        .map(|(k, _)| **k)
        .reduce(|a, b| a * b)
        .expect("Input should have more than three unique values")
}

fn part_2(input: &[i32]) -> i32 {
    input
        .iter()
        .counts()
        .iter()
        .k_smallest_by(3, |(_, a), (_, b)| a.cmp(b))
        .map(|(k, _)| **k)
        .reduce(|a, b| a * b)
        .expect("Input should have more than three unique values")
}

fn main() {
    const INPUT: &str = include_str!("../../inputs/01/input.txt");
    solve!(INPUT, parse_input, part_1, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::LazyLock;

    static EX: LazyLock<Vec<i32>> =
        LazyLock::new(|| parse_input(include_str!("../../inputs/01/ex.txt")));
    static SOL_1: LazyLock<i32> = LazyLock::new(|| {
        include_str!("../../inputs/01/ex_sol_1.txt")
            .trim()
            .parse()
            .unwrap()
    });
    static SOL_2: LazyLock<i32> = LazyLock::new(|| {
        include_str!("../../inputs/01/ex_sol_2.txt")
            .trim()
            .parse()
            .unwrap()
    });

    #[test]
    fn test_part1() {
        assert_eq!(part_1(&EX), *SOL_1);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part_2(&EX), *SOL_2);
    }
}
