use advent_of_code_2026::solve;
use itertools::Itertools;

fn parse_input(input: &str) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines()
        .map(|l| l.chars().map(|c| matches!(c, '#')).collect_vec())
        .collect_vec()
}

fn part_1(input: &[Vec<bool>]) -> i32 {
    let row_count = input.len();
    let col_count = input[0].len();

    (0..row_count - 1)
        .flat_map(|r| {
            (0..col_count - 1).filter_map(move |c| {
                if input[r][c] { Some((r, c)) } else { None }
            })
        })
        .map(|(r, c)| {
            (1..(row_count - r).min(col_count - c))
                .filter(|d| {
                    input[r + d][c + d] && input[r + d][c] && input[r][c + d]
                })
                .count() as i32
        })
        .sum()
}

fn part_2(input: &[Vec<bool>]) -> i32 {
    let row_count = input.len();
    let col_count = input[0].len();

    (0..row_count - 1)
        .flat_map(|r| {
            (0..col_count - 1).filter_map(move |c| {
                if input[r][c] { Some((r, c)) } else { None }
            })
        })
        .map(|(r, c)| {
            (0..(row_count - r - 1).min(c + 1))
                .flat_map(|dr| {
                    (1..(col_count - c).min(row_count - r - dr))
                        .map(move |dc| (dr, dc))
                })
                .filter(|(dr, dc)| {
                    // bottom-left -> bottom-right -> top-right
                    input[r + dc][c - dr]
                        && input[r + dr + dc][c + dc - dr]
                        && input[r + dr][c + dc]
                })
                .count() as i32
        })
        .sum()
}

fn main() {
    const INPUT: &str = include_str!("../../inputs/03/input.txt");
    solve!(INPUT, parse_input, part_1, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use seq_macro::seq;

    seq!(N in 01..=10 {
        const EX_1: [&str; 10] = [
            #(include_str!(
                concat!(
                    "../../inputs/03/ex_1_",
                    stringify!(N),
                    ".txt"
                )
            ).trim_ascii(),)*
        ];
    });
    seq!(N in 01..=10 {
        const SOL_1: [i32; 10] = [
            #(
                match i32::from_str_radix(
                    include_str!(
                        concat!(
                            "../../inputs/03/ex_1_",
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
    seq!(N in 01..=08 {
        const EX_2: [&str; 8] = [
            #(include_str!(
                concat!(
                    "../../inputs/03/ex_2_",
                    stringify!(N),
                    ".txt"
                )
            ).trim_ascii(),)*
        ];
    });
    seq!(N in 01..=08 {
        const SOL_2: [i32; 8] = [
            #(
                match i32::from_str_radix(
                    include_str!(
                        concat!(
                            "../../inputs/03/ex_2_",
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
            assert_eq!(
                part_2(&parse_input(ex)),
                sol,
                "Failed on example:\n{}",
                ex
            );
        }
    }
}
