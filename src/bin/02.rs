use advent_of_code_2026::solve;
use itertools::Itertools;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const COUNT: u8 = 6;

    const fn try_from_char(c: char) -> Result<Self, ()> {
        match c {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(()),
        }
    }
}

fn parse_input(input: &str) -> Vec<Waypoint> {
    input
        .trim()
        .chars()
        .map(|c| Waypoint::try_from_char(c).unwrap())
        .collect_vec()
}

fn part_1<'a>(input: impl IntoIterator<Item = &'a Waypoint>) -> i32 {
    input
        .into_iter()
        .fold((Waypoint::Red, 0), |(curr, dist), &w| {
            (
                w,
                dist + i32::from(
                    (w as u8) + (if w <= curr { Waypoint::COUNT } else { 0 })
                        - (curr as u8),
                ),
            )
        })
        .1
}

fn part_2<'a>(input: impl IntoIterator<Item = &'a Waypoint>) -> i32 {
    let order = |w: &Waypoint| match w {
        Waypoint::Red => 0,
        _ => Waypoint::COUNT - (*w as u8),
    };

    part_1(
        input
            .into_iter()
            .sorted_by(|&a, &b| order(a).cmp(&order(b))),
    )
}

fn main() {
    const INPUT: &str = include_str!("../../inputs/02/input.txt");
    solve!(INPUT, parse_input, part_1, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{iter::zip, sync::LazyLock};

    const EX_COUNT: usize = 4;

    static EX_1: LazyLock<[Vec<Waypoint>; EX_COUNT]> = LazyLock::new(|| {
        [
            parse_input(include_str!("../../inputs/02/ex_1_1.txt")),
            parse_input(include_str!("../../inputs/02/ex_1_2.txt")),
            parse_input(include_str!("../../inputs/02/ex_1_3.txt")),
            parse_input(include_str!("../../inputs/02/ex_1_4.txt")),
        ]
    });
    static SOL_1: LazyLock<[i32; EX_COUNT]> = LazyLock::new(|| {
        [
            include_str!("../../inputs/02/ex_1_1_sol.txt"),
            include_str!("../../inputs/02/ex_1_2_sol.txt"),
            include_str!("../../inputs/02/ex_1_3_sol.txt"),
            include_str!("../../inputs/02/ex_1_4_sol.txt"),
        ]
        .map(|s| s.trim().parse().unwrap())
    });
    static EX_2: LazyLock<[Vec<Waypoint>; EX_COUNT]> = LazyLock::new(|| {
        [
            parse_input(include_str!("../../inputs/02/ex_2_1.txt")),
            parse_input(include_str!("../../inputs/02/ex_2_2.txt")),
            parse_input(include_str!("../../inputs/02/ex_2_3.txt")),
            parse_input(include_str!("../../inputs/02/ex_2_4.txt")),
        ]
    });
    static SOL_2: LazyLock<[i32; EX_COUNT]> = LazyLock::new(|| {
        [
            include_str!("../../inputs/02/ex_2_1_sol.txt"),
            include_str!("../../inputs/02/ex_2_2_sol.txt"),
            include_str!("../../inputs/02/ex_2_3_sol.txt"),
            include_str!("../../inputs/02/ex_2_4_sol.txt"),
        ]
        .map(|s| s.trim().parse().unwrap())
    });

    #[test]
    fn test_part1() {
        for (ex, &sol) in zip(&*EX_1, &*SOL_1) {
            assert_eq!(part_1(ex), sol);
        }
    }

    #[test]
    fn test_part2() {
        for (ex, &sol) in zip(&*EX_2, &*SOL_2) {
            assert_eq!(part_2(ex), sol);
        }
    }
}
