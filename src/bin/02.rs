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
    use seq_macro::seq;

    seq!(N in 1..=4 {
        const EX_1: [&str; 4] = [
            #(include_str!(
                concat!(
                    "../../inputs/02/ex_1_",
                    stringify!(N),
                    ".txt"
                )
            ).trim_ascii(),)*
        ];
    });
    seq!(N in 1..=4 {
        const SOL_1: [i32; 4] = [
            #(
                match i32::from_str_radix(
                    include_str!(
                        concat!(
                            "../../inputs/02/ex_1_",
                            stringify!(N),
                            "_sol.txt"
                        )
                    ).trim_ascii(),
                    10
                ) {
                    Ok(n) => n,
                    Err(_) => panic!(),
                },
            )*
        ];
    });
    seq!(N in 1..=4 {
        const EX_2: [&str; 4] = [
            #(include_str!(
                concat!(
                    "../../inputs/02/ex_2_",
                    stringify!(N),
                    ".txt"
                )
            ).trim_ascii(),)*
        ];
    });
    seq!(N in 1..=4 {
        const SOL_2: [i32; 4] = [
            #(
                match i32::from_str_radix(
                    include_str!(
                        concat!(
                            "../../inputs/02/ex_2_",
                            stringify!(N),
                            "_sol.txt"
                        )
                    ).trim_ascii(),
                    10
                ) {
                    Ok(n) => n,
                    Err(_) => panic!(),
                },
            )*
        ];
    });

    #[test]
    fn test_part1() {
        for (ex, sol) in EX_1.iter().zip(SOL_1) {
            assert_eq!(part_1(&parse_input(ex)), sol);
        }
    }

    #[test]
    fn test_part2() {
        for (ex, sol) in EX_2.iter().zip(SOL_2) {
            assert_eq!(part_2(&parse_input(ex)), sol);
        }
    }
}
