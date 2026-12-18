use std::{fmt::Display, time::Instant};

pub fn solve<T, U: Display, V: Display>(
    raw_input: &str,
    parser: impl FnOnce(&str) -> T,
    part_1: impl FnOnce(&T) -> U,
    part_2: impl FnOnce(&T) -> Option<V>,
) {
    let mut start = Instant::now();
    let input = parser(raw_input);
    println!("Parsing took {:.3?}", start.elapsed());

    start = Instant::now();
    let part_1_sol = part_1(&input);
    println!("Part 1: {} (took {:.3?})", part_1_sol, start.elapsed());

    start = Instant::now();
    let part_2_sol = part_2(&input);

    if let Some(part_2_sol) = part_2_sol {
        println!("Part 2: {} (took {:.3?})", part_2_sol, start.elapsed());
    }
}

#[macro_export]
macro_rules! solve {
    ($raw:expr, $parser:expr, $p1:expr $(,)?) => {
        solve($raw, $parser, |input| ($p1)(input), |_| None::<i32>)
    };

    ($raw:expr, $parser:expr, $p1:expr, $p2:expr $(,)?) => {
        solve(
            $raw,
            $parser,
            |input| ($p1)(input),
            |input| Some(($p2)(input)),
        )
    };
}
