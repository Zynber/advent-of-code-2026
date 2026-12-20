use std::borrow::Borrow;
use std::collections::HashMap;
use std::iter::repeat_with;
use std::ops::{Add, Div, Mul, MulAssign, Sub, SubAssign};
use std::sync::LazyLock;

use advent_of_code_2026::solve;
use itertools::Itertools;
use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    const fn from_str(src: &str) -> Result<Self, ()> {
        let b = src.as_bytes();
        let mut i = 0;

        while i < src.len() {
            if b[i] == b',' {
                break;
            }

            i += 1;
        }

        let (x_b, y_b_) = b.split_at(i);
        let (_, y_b) = y_b_.split_first().unwrap();

        let (Ok(x_str), Ok(y_str)) = (str::from_utf8(x_b), str::from_utf8(y_b))
        else {
            return Err(());
        };

        let (Ok(x), Ok(y)) = (
            i32::from_str_radix(x_str, 10),
            i32::from_str_radix(y_str, 10),
        ) else {
            return Err(());
        };

        Ok(Point::new(x, y))
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&format!("{},{}", self.x, self.y), f)
    }
}

impl std::str::FromStr for Point {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut it = s.split(",");

        Ok(Self::new(
            it.next().unwrap().parse().unwrap(),
            it.next().unwrap().parse().unwrap(),
        ))
    }
}

impl<R: Borrow<Point>> Add<R> for &Point {
    type Output = Point;

    fn add(self, rhs: R) -> Self::Output {
        let rhs = rhs.borrow();

        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<R: Borrow<Point>> Add<R> for Point {
    type Output = Self;

    fn add(self, rhs: R) -> Self::Output {
        &self + rhs
    }
}

impl<R: Borrow<Point>> Sub<R> for &Point {
    type Output = Point;

    fn sub(self, rhs: R) -> Self::Output {
        let rhs = rhs.borrow();

        Point::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<R: Borrow<Point>> Sub<R> for Point {
    type Output = Self;

    fn sub(self, rhs: R) -> Self::Output {
        &self - rhs
    }
}

impl<R: Borrow<Point>> SubAssign<R> for Point {
    fn sub_assign(&mut self, rhs: R) {
        *self = *self - rhs.borrow();
    }
}

impl<R: Borrow<i32>> Mul<R> for &Point {
    type Output = Point;

    fn mul(self, rhs: R) -> Self::Output {
        let rhs = rhs.borrow();

        Point::new(self.x * rhs, self.y * rhs)
    }
}

impl<R: Borrow<i32>> Mul<R> for Point {
    type Output = Self;

    fn mul(self, rhs: R) -> Self::Output {
        &self * rhs.borrow()
    }
}

impl<R: Borrow<i32>> MulAssign<R> for Point {
    fn mul_assign(&mut self, rhs: R) {
        *self = *self * rhs.borrow();
    }
}

impl<R: Borrow<i32>> Div<R> for &Point {
    type Output = Point;

    fn div(self, rhs: R) -> Self::Output {
        let rhs = rhs.borrow();

        Point::new(self.x / rhs, self.y / rhs)
    }
}

impl<R: Borrow<i32>> Div<R> for Point {
    type Output = Self;

    fn div(self, rhs: R) -> Self::Output {
        &self / rhs.borrow()
    }
}

#[derive(Debug, Clone, Copy)]
enum Instruction<T = usize> {
    Position { position: Point },
    Offset { offset: Point, from: T },
    Between { others: [T; 2] },
}

impl Instruction {
    fn parse(src: &str) -> (&str, Instruction<&str>) {
        static RE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"(?<location>[A-Z]+) is (?:(?:at (?<position>[0-9]+,[0-9]+))|(?:(?<offset>[+-][0-9]+,[+-][0-9]+) from (?<from>[A-Z]+))|(?:between (?<other_a>[A-Z]+) and (?<other_b>[A-Z]+)))"
            ).unwrap()
        });

        let captures = RE.captures(src).unwrap();

        let location = captures
            .name("location")
            .map_or_else(|| panic!(), |m| m.as_str());

        if let Some(position) = captures
            .name("position")
            .map(|m| m.as_str().parse().unwrap())
        {
            (location, Instruction::Position { position })
        } else if let (Some(offset), Some(from)) = (
            captures.name("offset").map(|m| m.as_str().parse().unwrap()),
            captures.name("from").map(|m| m.as_str()),
        ) {
            (location, Instruction::Offset { offset, from })
        } else if let (Some(other_a), Some(other_b)) = (
            captures.name("other_a").map(|m| m.as_str()),
            captures.name("other_b").map(|m| m.as_str()),
        ) {
            (
                location,
                Instruction::Between {
                    others: [other_a, other_b],
                },
            )
        } else {
            panic!()
        }
    }
}

fn parse_input(input: &str) -> Vec<(&str, Instruction<&str>)> {
    input.lines().map(|line| Instruction::parse(line)).collect()
}

fn intern<'a>(pool: &mut HashMap<&'a str, usize>, id: &'a str) -> usize {
    let next = pool.len();
    *pool.entry(id).or_insert(next)
}

fn find_position(instructions: &[Option<Instruction>], id: usize) -> Point {
    match instructions[id] {
        Some(Instruction::Position { position }) => position,
        Some(Instruction::Offset { offset, from }) => {
            find_position(instructions, from) + offset
        }
        Some(Instruction::Between { others }) => {
            (find_position(instructions, others[0])
                + find_position(instructions, others[1]))
                / 2
        }
        None => panic!(),
    }
}

fn part_1(input: &[(&str, Instruction<&str>)]) -> Point {
    let mut index = HashMap::new();
    let mut instructions = vec![];

    for (location, instruction) in input {
        let location_id = intern(&mut index, location);

        if instructions.len() <= location_id {
            instructions.extend(
                repeat_with(|| None).take(location_id - instructions.len() + 1),
            );
        }

        instructions[location_id] = match instruction {
            &Instruction::Position { position } => {
                Some(Instruction::Position { position })
            }
            &Instruction::Offset { offset, from } => {
                Some(Instruction::Offset {
                    offset,
                    from: intern(&mut index, from),
                })
            }
            Instruction::Between { others } => Some(Instruction::Between {
                others: others.map(|other| intern(&mut index, other)),
            }),
        }
    }

    find_position(&instructions, index["SHOVEL"])
}

fn ensure_len<T: Clone>(vec: &mut Vec<T>, fill: T, len: usize) {
    if vec.len() < len {
        vec.extend(vec![fill; len - vec.len()]);
    }
}

fn part_2(input: &[(&str, Instruction<&str>)]) -> Point {
    let mut location_name_to_id = HashMap::new();
    let mut matrix: Vec<Vec<i32>> = vec![];
    let mut b = vec![];

    for (location, instruction_str) in input {
        let location_id = intern(&mut location_name_to_id, location);
        let row = matrix.push_mut(vec![]);

        match instruction_str {
            &Instruction::Position { position } => {
                ensure_len(row, 0, location_id + 1);
                row[location_id] = 1;
                b.push(position);
            }
            &Instruction::Offset { offset, from } => {
                let from = intern(&mut location_name_to_id, from);
                ensure_len(row, 0, location_id.max(from) + 1);
                row[location_id] = 1;
                row[from] = -1;
                b.push(offset);
            }
            Instruction::Between { others } => {
                let others =
                    others.map(|other| intern(&mut location_name_to_id, other));
                ensure_len(
                    row,
                    0,
                    location_id.max(others[0]).max(others[1]) + 1,
                );
                row[location_id] = 2;
                row[others[0]] = -1;
                row[others[1]] = -1;
                b.push(Point::new(0, 0));
            }
        };
    }

    let col_count = location_name_to_id.len();

    for row in matrix.iter_mut() {
        ensure_len(row, 0, col_count);
    }

    // Gauss-Jordan elimination
    for col_idx in 0..location_name_to_id.len() {
        let mut row_indices = matrix
            .iter()
            .positions(|row| row[col_idx] != 0)
            .collect_vec();

        // ERO in a loop for when destination row at col_idx is not an exact
        // multiple of pivot
        'a: loop {
            let pivot_row_idx = {
                let Some(i) = row_indices
                    .iter()
                    .enumerate()
                    .filter(|(_, row_idx)| {
                        matrix[**row_idx].iter().position(|v| *v != 0).unwrap()
                            == col_idx
                    })
                    .min_by(|(_, a), (_, b)| {
                        matrix[**a][col_idx]
                            .abs()
                            .cmp(&matrix[**b][col_idx].abs())
                    })
                    .map(|(idx, _)| idx)
                else {
                    break;
                };

                row_indices.swap_remove(i)
            };

            for i in (0..row_indices.len()).rev() {
                let row_idx = row_indices[i];
                let [pivot_row, dest_row] =
                    matrix.get_disjoint_mut([pivot_row_idx, row_idx]).unwrap();

                if dest_row[col_idx].abs() < pivot_row[col_idx].abs() {
                    let mult =
                        (pivot_row[col_idx] / dest_row[col_idx]).abs().max(2);

                    for v in dest_row.iter_mut() {
                        *v *= mult;
                    }

                    b[row_idx] *= mult;
                }

                let mult = dest_row[col_idx] / pivot_row[col_idx];
                let [pivot_b, dest_b] =
                    b.get_disjoint_mut([pivot_row_idx, row_idx]).unwrap();

                for col_idx in col_idx..col_count {
                    dest_row[col_idx] -= pivot_row[col_idx] * mult;
                }

                *dest_b -= *pivot_b * mult;

                if dest_row[col_idx] == 0 {
                    row_indices.swap_remove(i);
                }
            }

            row_indices.push(pivot_row_idx);

            let mut nonzero = 0;

            for row_idx in &row_indices {
                if matrix[*row_idx][col_idx] != 0 {
                    nonzero += 1;
                }

                if nonzero > 1 {
                    continue 'a;
                }
            }

            break;
        }
    }

    let goal_id = location_name_to_id["X"];
    let (row_idx, row) = matrix
        .iter()
        .find_position(|row| row[goal_id] != 0)
        .unwrap();

    b[row_idx] / row[goal_id]
}

fn main() {
    const INPUT: &str = include_str!("../../inputs/07/input.txt");
    solve!(INPUT, parse_input, part_1, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::panic;

    const EX: &str = include_str!("../../inputs/07/ex.txt");
    const SOL: Point = match Point::from_str(
        include_str!("../../inputs/07/ex_sol.txt").trim_ascii(),
    ) {
        Ok(p) => p,
        Err(_) => panic!(),
    };

    #[test]
    fn test_part1() {
        assert_eq!(part_1(&parse_input(EX)), SOL);
    }
}
