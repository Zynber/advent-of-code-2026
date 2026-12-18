// DIDN'T INSPECT THE INPUT STRUCTURE AND ASSUMED GAPS IN GRID EXIST AWARD 🤡

use core::panic;
#[cfg(debug_assertions)]
use std::io::Write;
use std::{
    borrow::Borrow,
    collections::{HashMap, HashSet},
    mem::take,
};
#[cfg(debug_assertions)]
use std::{fmt::Display, fs::File, io::BufWriter};

#[cfg(debug_assertions)]
use advent_of_code_2026::tree_prefix;
use advent_of_code_2026::{debug_writeln, solve};
use bimap::BiMap;
use itertools::Itertools;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    const UP: Self = Self { x: 0, y: 1 };
    const RIGHT: Self = Self { x: 1, y: 0 };
    const DOWN: Self = Self { x: 0, y: -1 };
    const LEFT: Self = Self { x: -1, y: 0 };
    const DIRECTIONS: [Self; 4] =
        [Self::UP, Self::RIGHT, Self::DOWN, Self::LEFT];

    fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    fn adjacents(&self) -> impl Iterator<Item = Self> {
        Self::DIRECTIONS.iter().map(|dir| *self + *dir)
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
        Ok(Point::new(
            it.next().unwrap().parse().unwrap(),
            it.next().unwrap().parse().unwrap(),
        ))
    }
}

impl std::ops::Add for &Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Add for Point {
    type Output = Point;
    fn add(self, rhs: Self) -> Self::Output {
        &self + &rhs
    }
}

impl std::ops::Sub for &Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        &self - &rhs
    }
}

fn parse_input(input: &str) -> HashMap<usize, HashSet<usize>> {
    input
        .lines()
        .map(|l| {
            let mut it = l.split('-');
            let light = it.next().unwrap().parse().unwrap();

            let links = it
                .next()
                .unwrap()
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect_vec();
            (light, links)
        })
        .fold(Default::default(), |mut acc, (light_id, neighbor_ids)| {
            acc.entry(light_id).or_default().extend(neighbor_ids.iter());

            for neighbor_id in neighbor_ids {
                acc.entry(neighbor_id).or_default().insert(light_id);
            }

            acc
        })
}

fn parse_supp(input: &str) -> (usize, Vec<(usize, Point)>) {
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
            .collect_vec(),
    )
}

struct Frame {
    candidate_id: usize,
    candidate_positions: Vec<Point>,
    idx: usize,
    domains_to_restore: HashMap<usize, Domain>,
    assignments_to_restore: Vec<usize>,
}

impl Frame {
    fn new(candidate_id: usize, candidate_positions: Vec<Point>) -> Frame {
        Frame {
            candidate_id,
            candidate_positions,
            idx: 0,
            domains_to_restore: HashMap::new(),
            assignments_to_restore: Vec::new(),
        }
    }
}

type Domain = Option<HashSet<Point>>;

#[cfg(debug_assertions)]
struct DisplayDomain<'a>(&'a Domain);

#[cfg(debug_assertions)]
impl Display for DisplayDomain<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Some(domain) => {
                write!(f, "{{{}}}", domain.iter().format(", "))
            }
            None => f.write_str("Undefined"),
        }
    }
}

struct Variable {
    constraints: HashSet<usize>,
    domain: Domain,
}

struct CspSolver {
    variables: HashMap<usize, Variable>,
    assignments: BiMap<usize, Point>,
    #[cfg(debug_assertions)]
    writer: BufWriter<File>,
}

impl CspSolver {
    fn new(
        initial_state: impl IntoIterator<Item = (usize, Point)>,
        constraints: &HashMap<usize, HashSet<usize>>,
        #[cfg(debug_assertions)] debug_output: &str,
    ) -> Self {
        let mut s = Self {
            variables: constraints
                .iter()
                .map(|(id, c)| {
                    (
                        *id,
                        Variable {
                            constraints: c.clone(),
                            domain: None,
                        },
                    )
                })
                .collect(),
            assignments: BiMap::from_iter(initial_state),
            #[cfg(debug_assertions)]
            writer: BufWriter::new(File::create(debug_output).unwrap()),
        };

        debug_writeln!(
            s.writer,
            "Initializing solver with initial assignments {:?}",
            s.assignments
        );

        for (id, pos) in &s.assignments {
            s.variables.get_mut(id).unwrap().domain =
                Some(HashSet::from([*pos]));
        }

        if let Err(msg) = s.narrow_domains_by_assigned_neighbor(
            s.assignments.left_values().copied().collect_vec(),
        ) {
            debug_writeln!(s.writer, msg);
            panic!()
        }

        s
    }

    fn narrow_domains_by_assigned_neighbor(
        &mut self,
        new_assignments: impl IntoIterator<Item = impl Borrow<usize>>,
    ) -> Result<Vec<(usize, Domain)>, String> {
        debug_writeln!(self.writer, "Narrow by assigned neighbor: BEGIN");

        let mut new_domains = Vec::new();

        for (new_assignment_unassigned_neighbor, assigned_neighbor_positions) in
            new_assignments
                .into_iter()
                .flat_map(|new_assignment| {
                    self.variables[new_assignment.borrow()].constraints.iter()
                })
                .unique()
                .filter_map(|new_assignment_neighbor| {
                    match self
                        .assignments
                        .contains_left(new_assignment_neighbor)
                    {
                        true => None,
                        false => Some((
                            *new_assignment_neighbor,
                            self.variables[new_assignment_neighbor]
                                .constraints
                                .iter()
                                .filter_map(|n| {
                                    self.assignments.get_by_left(n)
                                }),
                        )),
                    }
                })
        {
            let new_domain = assigned_neighbor_positions
                .map(|assigned_neighbor_position| {
                    assigned_neighbor_position
                        .adjacents()
                        .filter(|adj| !self.assignments.contains_right(adj))
                        .collect::<HashSet<Point>>()
                })
                .reduce(|a, b| a.intersection(&b).copied().collect())
                .unwrap_or(HashSet::new());

            if new_domain.is_empty() {
                return Err(format!(
                    "Domain of {new_assignment_unassigned_neighbor} would narrow from {{{}}} to the empty set",
                    self.variables[&new_assignment_unassigned_neighbor]
                        .domain
                        .as_ref()
                        .map_or("None".to_owned(), |d| format!(
                            "{}",
                            d.iter().format(", ")
                        ))
                ));
            }

            debug_writeln!(
                self.writer,
                tree_prefix!(
                    1,
                    mid,
                    "Narrowed domain of {new_assignment_unassigned_neighbor} to {{{}}}",
                    new_domain.iter().format(", ")
                )
            );

            new_domains.push((new_assignment_unassigned_neighbor, new_domain));
        }

        debug_writeln!(
            self.writer,
            tree_prefix!(1, end, "Narrow by assigned neighbor: DONE")
        );

        Ok(new_domains
            .into_iter()
            .map(|(id, new_domain)| {
                (
                    id,
                    self.variables
                        .get_mut(&id)
                        .unwrap()
                        .domain
                        .replace(new_domain),
                )
            })
            .collect_vec())
    }

    fn narrow_domains_by_distinct(
        &mut self,
        new_assignments: impl IntoIterator<Item = impl Borrow<Point>>,
    ) -> Result<Vec<(usize, Domain)>, String> {
        debug_writeln!(self.writer, "Narrow domain by distinct: BEGIN");

        let new_assignments: HashSet<_> =
            new_assignments.into_iter().map(|id| *id.borrow()).collect();
        let mut new_domains = vec![];

        for (id, domain) in self.variables.iter().filter_map(|(id, var)| {
            match self.assignments.contains_left(id) {
                true => None,
                false => var.domain.as_ref().map(|domain| (id, domain)),
            }
        }) {
            let new_domain = domain - &new_assignments;

            if new_domain.is_empty() {
                return Err(format!(
                    "All distinct constraint: ERR\n\
                       Domain of {id} would narrow to the empty set"
                ));
            }

            if domain.len() != new_domain.len() {
                new_domains.push((*id, new_domain));

                debug_writeln!(
                    self.writer,
                    tree_prefix!(
                        1,
                        mid,
                        "Removed {} from domain of {id}",
                        (domain & &new_assignments).iter().next().unwrap()
                    )
                );
            }
        }

        debug_writeln!(
            self.writer,
            tree_prefix!(1, end, "Narrow domain by distinct: DONE")
        );

        Ok(new_domains
            .into_iter()
            .map(|(id, new_domain)| {
                (
                    id,
                    self.variables
                        .get_mut(&id)
                        .unwrap()
                        .domain
                        .replace(new_domain),
                )
            })
            .collect_vec())
    }

    fn assign_singleton_domains<T: Borrow<usize>>(
        &mut self,
        ids_to_check: impl IntoIterator<Item = T>,
    ) -> Vec<(T, Point)> {
        debug_writeln!(self.writer, "Assign singleton domains: BEGIN");

        let assigned = ids_to_check
            .into_iter()
            .filter_map(|id| {
                match self.variables[id.borrow()].domain.as_ref() {
                    Some(domain) if domain.len() == 1 => {
                        let pos = domain.iter().next().unwrap();

                        debug_writeln!(
                            self.writer,
                            tree_prefix!(
                                1,
                                mid,
                                "Assigned {} to {pos}",
                                id.borrow()
                            )
                        );

                        self.assignments
                            .insert_no_overwrite(*id.borrow(), *pos)
                            .unwrap();

                        Some((id, *pos))
                    }
                    _ => None,
                }
            })
            .collect_vec();

        debug_writeln!(
            self.writer,
            tree_prefix!(1, end, "Assign singleton domains: DONE")
        );
        assigned
    }

    fn choose_next_variable(&self) -> Option<(usize, Vec<Point>)> {
        self.variables
            .iter()
            .filter_map(|(id, var)| match var.domain.as_ref() {
                Some(domain) if domain.len() > 1 => Some((id, domain)),
                _ => None,
            })
            .min_by(|(_, a), (_, b)| a.len().cmp(&b.len()))
            .map(|(id, domain)| (*id, domain.iter().copied().collect_vec()))
    }

    fn all_assigned(&self) -> bool {
        self.variables
            .keys()
            .all(|id| self.assignments.contains_left(id))
    }

    fn solve(&mut self) -> bool {
        debug_writeln!(self.writer, "solve(): BEGIN");

        let mut stack = vec![{
            let (id, domain) = self.choose_next_variable().unwrap();
            Frame::new(id, domain)
        }];

        while let Some(frame) = stack.last_mut() {
            if frame.idx >= frame.candidate_positions.len() {
                frame.domains_to_restore.insert(
                    frame.candidate_id,
                    Some(HashSet::from_iter(take(
                        &mut frame.candidate_positions,
                    ))),
                );
                frame.assignments_to_restore.push(frame.candidate_id);
            }

            for (id, domain) in take(&mut frame.domains_to_restore) {
                debug_writeln!(
                    self.writer,
                    "Reset domain of {id} to {{{}}}",
                    domain.as_ref().map_or("None".to_owned(), |d| format!(
                        "{}",
                        d.iter().format(", ")
                    ))
                );
                self.variables.get_mut(&id).unwrap().domain = domain;
            }

            for id in take(&mut frame.assignments_to_restore) {
                #[cfg(not(debug_assertions))]
                self.assignments.remove_by_left(&id).unwrap();

                #[cfg(debug_assertions)]
                let (_, pos) = self.assignments.remove_by_left(&id).unwrap();
                debug_writeln!(
                    self.writer,
                    "Revert assignment of {id} to {pos}"
                )
            }

            if frame.idx >= frame.candidate_positions.len() {
                debug_writeln!(
                    self.writer,
                    "Backtracking from {}",
                    frame.candidate_id
                );

                stack.pop();
                continue;
            }

            debug_writeln!(
                self.writer,
                "Trying {} @ {}",
                frame.candidate_id,
                frame.candidate_positions[frame.idx]
            );

            self.assignments.insert(
                frame.candidate_id,
                frame.candidate_positions[frame.idx],
            );
            self.variables.get_mut(&frame.candidate_id).unwrap().domain =
                Some(HashSet::from([frame.candidate_positions[frame.idx]]));

            // let mut assignment_history = vec![frame.candidate_id];
            let mut assignments_to_evaluate = vec![(
                frame.candidate_id,
                frame.candidate_positions[frame.idx],
            )];
            // let mut original_domains: HashMap<usize, Domain> = HashMap::new();

            let result: Result<(), String> = 'narrow: {
                while !assignments_to_evaluate.is_empty() {
                    let ids_to_check = (match self.narrow_domains_by_distinct(
                        assignments_to_evaluate.iter().map(|(_, pos)| pos),
                    ) {
                        Ok(domains) => {
                            let mut ret = vec![];

                            for (id, domain) in domains {
                                ret.push(id);
                                frame
                                    .domains_to_restore
                                    .entry(id)
                                    .or_insert(domain);
                            }

                            ret
                        }

                        Err(msg) => break 'narrow Err(msg),
                    })
                    .into_iter()
                    .chain(
                        match self.narrow_domains_by_assigned_neighbor(
                            assignments_to_evaluate.iter().map(|(id, _)| id),
                        ) {
                            Ok(domains) => {
                                let mut ret = vec![];

                                for (id, domain) in domains {
                                    ret.push(id);
                                    frame
                                        .domains_to_restore
                                        .entry(id)
                                        .or_insert(domain);
                                }

                                ret
                            }

                            Err(msg) => break 'narrow Err(msg),
                        },
                    )
                    .unique();

                    assignments_to_evaluate =
                        self.assign_singleton_domains(ids_to_check);
                    frame.assignments_to_restore.extend(
                        assignments_to_evaluate.iter().map(|(id, _)| id),
                    );
                }

                Ok(())
            };

            frame.idx += 1;

            if let Err(msg) = result {
                debug_writeln!(self.writer, tree_prefix!(1, end, msg));
                continue;
            }

            stack.push({
                match self.choose_next_variable() {
                    Some((id, domain)) => Frame::new(id, domain),
                    None => match self.all_assigned() {
                        true => return true,
                        false => continue,
                    },
                }
            });
        }

        false
    }
}

fn part_1(input: &HashMap<usize, HashSet<usize>>) -> usize {
    let init_id = 1;

    let mut solver = CspSolver::new(
        [
            (init_id, Point::new(0, 0)),
            (*input[&init_id].iter().next().unwrap(), Point::new(1, 0)),
        ],
        input,
        #[cfg(debug_assertions)]
        "output_01.txt",
    );

    if !solver.solve() {
        debug_writeln!(
            solver.writer,
            "Unassigned IDs: {{{}}}",
            solver
                .variables
                .keys()
                .filter(|id| !solver.assignments.contains_left(id))
                .join(", ")
        );

        debug_writeln!(
            solver.writer,
            "Domains: {{\n{}\n}}\nAssignments: {:#?}",
            solver
                .variables
                .iter()
                .map(|(id, var)| format!(
                    "{id}: {}",
                    DisplayDomain(&var.domain)
                ))
                .join("\n"),
            solver.assignments
        );

        panic!()
    }

    let (xmin, xmax, ymin, ymax) = solver.assignments.right_values().fold(
        (0, 0, 0, 0),
        |(xmin, xmax, ymin, ymax), pos| {
            (
                xmin.min(pos.x),
                xmax.max(pos.x),
                ymin.min(pos.y),
                ymax.max(pos.y),
            )
        },
    );

    debug_writeln!(
        solver.writer,
        "(xmin={xmin}, xmax={xmax}, ymin={ymin}, ymax={ymax})"
    );

    *solver
        .assignments
        .get_by_right(&Point {
            x: (xmax + xmin) / 2,
            y: (ymax + ymin) / 2,
        })
        .unwrap()
}

fn part_2(
    input: &HashMap<usize, HashSet<usize>>,
    initial_state: impl IntoIterator<Item = (usize, Point)>,
    id: impl Borrow<usize>,
) -> Point {
    let mut solver = CspSolver::new(
        initial_state,
        input,
        #[cfg(debug_assertions)]
        "output_02.txt",
    );

    if !solver.solve() {
        debug_writeln!(
            solver.writer,
            "Unassigned IDs: {{{}}}",
            solver
                .variables
                .keys()
                .filter(|id| !solver.assignments.contains_left(id))
                .join(", ")
        );

        debug_writeln!(
            solver.writer,
            "Domains: {{\n{}\n}}\nAssignments: {:#?}",
            solver
                .variables
                .iter()
                .map(|(id, var)| format!(
                    "{id}: {}",
                    DisplayDomain(&var.domain)
                ))
                .join("\n"),
            solver.assignments
        );

        panic!()
    }

    *solver.assignments.get_by_left(id.borrow()).unwrap()
}

fn main() {
    const INPUT: &str = include_str!("../../inputs/06/input.txt");
    const INITIAL_STATE: &str = include_str!("../../inputs/06/input_supp.txt");
    let (id, initial_state) = parse_supp(INITIAL_STATE);

    solve!(INPUT, parse_input, part_1, |input| part_2(
        input,
        initial_state,
        id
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
            part_2(&parse_input(EX), initial_state, id),
            SOL_2.trim().parse().unwrap()
        );
    }
}
