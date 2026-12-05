use std::collections::HashSet;

use advent_of_code_2026::solve;
use itertools::{Itertools, iproduct};

#[derive(Debug)]
enum Button {
    Append { value: u32 },
    Multiply { value: u32 },
    Divide { value: u32 },
    Replace { from: char, to: String },
    Octal,
    Backspace,
}

impl Button {
    fn parse(s: &str) -> Self {
        debug_assert!(
            (s.chars().next(), s.chars().next_back()) == (Some('['), Some(']'))
        );

        match &s[1..s.len() - 1] {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ => {
                let chars = s.chars().collect_vec();

                match chars[1] {
                    '*' => Button::Multiply {
                        value: chars[2].to_digit(10).unwrap(),
                    },
                    '/' => Button::Divide {
                        value: chars[2].to_digit(10).unwrap(),
                    },
                    _ => match s.len() {
                        3 => Button::Append {
                            value: chars[1].to_digit(10).unwrap(),
                        },
                        _ => Button::Replace {
                            from: chars[1],
                            to: chars[4].to_string(),
                        },
                    },
                }
            }
        }
    }

    fn apply(&self, original: u32) -> u32 {
        match self {
            Self::Append { value } => original * 10 + value,
            Self::Multiply { value } => original * value,
            Self::Divide { value } => original / value,
            Self::Replace { from, to } => {
                original.to_string().replace(*from, to).parse().unwrap()
            }
            Self::Octal => {
                let mut oct_str = String::new();
                let mut v = original;

                loop {
                    let r = v % 8;
                    oct_str.push(char::from_digit(r, 8).unwrap());
                    v = (v - r) / 8;

                    if v == 0 {
                        break;
                    }
                }

                oct_str.chars().rev().collect::<String>().parse().unwrap()
            }
            Self::Backspace => original / 10,
        }
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    input.trim().split(' ').map(Button::parse).collect_vec()
}

fn part_1(input: &[Button]) -> i32 {
    let mut set = HashSet::new();

    for (a, b, c) in iproduct!(input, input, input) {
        set.insert(c.apply(b.apply(a.apply(0))));
    }

    set.iter().sum::<u32>() as i32
}

fn recurse(set: &mut HashSet<u32>, buttons: &[Button], curr: u32) {
    for button in buttons {
        let next = button.apply(curr);

        if next < 10000 && set.insert(next) {
            recurse(set, buttons, next);
        }
    }
}

fn part_2(input: &[Button]) -> i32 {
    let mut set = HashSet::new();
    set.insert(0);
    recurse(&mut set, input, 0);
    set.iter().sum::<u32>() as i32
}

fn main() {
    const INPUT: &str = include_str!("../../inputs/05/input.txt");
    solve!(INPUT, parse_input, part_1, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX_1: &str = include_str!("../../inputs/05/ex_1.txt");
    const SOL_1: i32 = match i32::from_str_radix(
        include_str!("../../inputs/05/ex_1_sol.txt").trim_ascii(),
        10,
    ) {
        Ok(n) => n,
        Err(_) => panic!(),
    };

    const EX_2: &str = include_str!("../../inputs/05/ex_2.txt");
    const SOL_2: i32 = match i32::from_str_radix(
        include_str!("../../inputs/05/ex_2_sol.txt").trim_ascii(),
        10,
    ) {
        Ok(n) => n,
        Err(_) => panic!(),
    };

    #[test]
    fn test_part1() {
        assert_eq!(part_1(&parse_input(EX_1)), SOL_1);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part_2(&parse_input(EX_2)), SOL_2);
    }
}
