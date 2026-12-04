use advent_of_code_2026::solve;
use itertools::Itertools;

fn parse_input(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect_vec()).collect_vec()
}

fn solve_barcode(barcode: &[char]) -> i32 {
    let constraints = barcode
        .iter()
        .enumerate()
        .filter_map(|(i, c)| if *c == '?' { None } else { Some((i, c)) })
        .collect_vec();

    let Some(&(end_idx, _)) = constraints.last() else {
        return 1;
    };

    for test_len in 1..=end_idx {
        if constraints.iter().all(|(constraint_idx, value)| {
            (constraint_idx % test_len..=end_idx)
                .step_by(test_len)
                .all(|check_idx| ['?', **value].contains(&barcode[check_idx]))
        }) {
            return test_len as i32;
        }
    }

    (end_idx + 1) as i32
}

fn part_1(input: &[Vec<char>]) -> i32 {
    input.iter().map(|b| solve_barcode(b)).sum()
}

fn part_2(input: &[Vec<char>]) -> i32 {
    solve_barcode(&input.iter().flatten().copied().collect_vec())
}

fn main() {
    const INPUT: &str = include_str!("../../inputs/04/input.txt");
    solve!(INPUT, parse_input, part_1, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use seq_macro::seq;

    seq!(N in 1..=6 {
        const EX_1: [&str; 6] = [
            #(include_str!(
                concat!(
                    "../../inputs/04/ex_1_",
                    stringify!(N),
                    ".txt"
                )
            ).trim_ascii(),)*
        ];
    });
    seq!(N in 1..=6 {
        const SOL_1: [i32; 6] = [
            #(
                match i32::from_str_radix(
                    include_str!(
                        concat!(
                            "../../inputs/04/ex_1_",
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
}
