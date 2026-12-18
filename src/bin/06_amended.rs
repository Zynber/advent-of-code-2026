// After rethinking my life decisions this is now done knowing that the grid is
// densely filled with no gaps

use std::collections::{HashMap, VecDeque};

use advent_of_code_2026::solve;
use itertools::{Itertools, iproduct};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

impl std::str::FromStr for Point {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut it = s[1..s.len() - 1].split(",");
        Ok(Self::new(
            it.next().unwrap().parse().unwrap(),
            it.next().unwrap().parse().unwrap(),
        ))
    }
}

impl std::ops::Add for &Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl std::ops::Add<Point> for &Point {
    type Output = Point;

    fn add(self, rhs: Point) -> Self::Output {
        self + &rhs
    }
}

impl std::ops::Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        &self + &rhs
    }
}

impl std::ops::Add<i32> for &Point {
    type Output = Point;

    fn add(self, rhs: i32) -> Self::Output {
        Point::new(self.x + rhs, self.y + rhs)
    }
}

impl std::ops::Add<i32> for Point {
    type Output = Self;

    fn add(self, rhs: i32) -> Self::Output {
        &self + rhs
    }
}

impl std::ops::Sub for &Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl std::ops::Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        &self - &rhs
    }
}

impl std::ops::Mul for &Point {
    type Output = Point;

    fn mul(self, rhs: Self) -> Self::Output {
        Point::new(self.x * rhs.x, self.y * rhs.y)
    }
}

impl std::ops::Mul<Point> for &Point {
    type Output = Point;

    fn mul(self, rhs: Point) -> Self::Output {
        self * &rhs
    }
}

impl std::ops::Mul for Point {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        &self * &rhs
    }
}

fn parse_supp(input: &str) -> (usize, [(usize, Point); 3]) {
    let mut lines_it = input.lines();

    (
        lines_it.next().unwrap().parse().unwrap(),
        lines_it
            .map(|l| {
                let mut it = l.splitn(2, " ");
                (it.next().unwrap().parse().unwrap(), {
                    let s = it.next().unwrap();
                    let mut it = s[1..s.len() - 1].split(",");
                    Point::new(
                        it.next().unwrap().parse().unwrap(),
                        it.next().unwrap().parse().unwrap(),
                    )
                })
            })
            .collect_array()
            .unwrap(),
    )
}

fn parse_input(input: &str) -> (Vec<Vec<usize>>, Vec<usize>) {
    let entries: Vec<(usize, Vec<usize>)> = input
        .lines()
        .map(|l| {
            let mut it = l.split('-');
            (
                it.next().unwrap().parse().unwrap(),
                it.next()
                    .unwrap()
                    .split(',')
                    .map(|s| s.parse().unwrap())
                    .collect(),
            )
        })
        .collect();

    let ids = entries
        .iter()
        .flat_map(|(id, n)| n.iter().chain([id]).collect_vec())
        .unique()
        .sorted()
        .copied()
        .collect_vec();

    let map: HashMap<_, _> =
        ids.iter().enumerate().map(|(i, id)| (id, i)).collect();

    (
        entries.into_iter().fold(
            vec![Vec::with_capacity(4); ids.len()],
            |mut acc, (id, neighbors)| {
                for neighbor in neighbors {
                    let idx_id = map[&id];
                    let idx_neighbor = map[&neighbor];

                    if !acc[idx_id].contains(&idx_neighbor) {
                        acc[idx_id].push(idx_neighbor);
                    }

                    if !acc[idx_neighbor].contains(&idx_id) {
                        acc[idx_neighbor].push(idx_id);
                    }
                }

                acc
            },
        ),
        ids,
    )
}

fn part_1(input: &(Vec<Vec<usize>>, Vec<usize>)) -> usize {
    let (graph, ids) = input;
    let mut queue = VecDeque::from_iter(
        graph.iter().positions(|n| n.len() == 2).map(|i| (i, 0)),
    );
    let mut queued = vec![false; graph.len()];

    for (i, _) in &queue {
        queued[*i] = true;
    }

    while let Some((curr, dist)) = queue.pop_front() {
        if queue.is_empty() {
            return ids[curr];
        }

        for &next in &graph[curr] {
            if queued[next] {
                continue;
            }

            queued[next] = true;
            queue.push_back((next, dist + 1));
        }
    }

    panic!()
}

fn part_2(
    input: &(Vec<Vec<usize>>, Vec<usize>),
    initial_state: &[(usize, Point); 3],
    goal_id: &usize,
) -> Point {
    let (graph, ids) = input;
    let initial_state = initial_state
        .map(|(id, p)| (ids.iter().find_position(|i| **i == id).unwrap().0, p));
    let mut dists = vec![[0; 2]; graph.len()];

    let corners = graph
        .iter()
        .positions(|n| n.len() == 2)
        .collect_array::<4>()
        .unwrap();

    let mut queue = VecDeque::from([(corners[0], 0)]);
    let mut queued = vec![false; graph.len()];
    queued[corners[0]] = true;

    while let Some((curr, dist)) = queue.pop_front() {
        dists[curr][0] = dist;

        for &next in &graph[curr] {
            if queued[next] {
                continue;
            }

            queued[next] = true;
            queue.push_back((next, dist + 1));
        }
    }

    let adj_corner = *corners[1..]
        .iter()
        .min_by(|a, b| dists[**a][0].cmp(&dists[**b][0]))
        .unwrap();

    queue.push_back((adj_corner, 0));
    queued.fill(false);
    queued[adj_corner] = true;

    while let Some((curr, dist)) = queue.pop_front() {
        dists[curr][1] = dist;

        for &next in &graph[curr] {
            if queued[next] {
                continue;
            }

            queued[next] = true;
            queue.push_back((next, dist + 1));
        }
    }

    let w = dists[adj_corner][0];
    let offsets = initial_state.map(|(i, _)| {
        Point::new(
            (dists[i][0] - dists[i][1] + w) / 2,
            (dists[i][0] + dists[i][1] - w) / 2,
        )
    });

    for transformation in
        iproduct!([-1, 1], [-1, 1]).flat_map(|(x_dir, y_dir)| {
            let v_1 = Point::new(x_dir, y_dir);
            let v_2 = v_1;
            let transformation_1: Box<dyn Fn(&Point) -> Point> =
                Box::new(move |p: &Point| p * v_1);
            let transformation_2: Box<dyn Fn(&Point) -> Point> =
                Box::new(move |p: &Point| {
                    let mut p = *p;
                    std::mem::swap(&mut p.x, &mut p.y);
                    p * v_2
                });

            [transformation_1, transformation_2]
        })
    {
        let translation = initial_state[0].1 - transformation(&offsets[0]);

        if offsets[1..].iter().zip(1..).all(|(offset, i)| {
            transformation(offset) + translation == initial_state[i].1
        }) {
            let i = ids.iter().position(|id| id == goal_id).unwrap();

            return transformation(&Point::new(
                (dists[i][0] - dists[i][1] + w) / 2,
                (dists[i][0] + dists[i][1] - w) / 2,
            )) + translation;
        }
    }

    panic!();
}

fn main() {
    const INPUT: &str = include_str!("../../inputs/06/input.txt");
    const INITIAL_STATE: &str = include_str!("../../inputs/06/input_supp.txt");
    let (id, initial_state) = parse_supp(INITIAL_STATE);

    solve!(INPUT, parse_input, part_1, |input| part_2(
        input,
        &initial_state,
        &id
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::panic;

    const EX: &str = include_str!("../../inputs/06/ex.txt");
    const SOL_1: usize = match usize::from_str_radix(
        include_str!("../../inputs/06/ex_1_sol.txt").trim_ascii(),
        10,
    ) {
        Ok(n) => n,
        Err(_) => panic!(),
    };

    const EX_2_SUPP: &str = include_str!("../../inputs/06/ex_2_supp.txt");
    const SOL_2: &str = include_str!("../../inputs/06/ex_2_sol.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part_1(&parse_input(EX)), SOL_1);
    }

    #[test]
    fn test_part2() {
        let (id, initial_state) = parse_supp(EX_2_SUPP);
        assert_eq!(
            part_2(&parse_input(EX), &initial_state, &id),
            SOL_2.trim().parse().unwrap()
        );
    }
}
