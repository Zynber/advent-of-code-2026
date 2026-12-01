use std::{borrow::Borrow, time::Instant};

pub fn solve<U: ?Sized, T: Borrow<U>>(
    raw_input: &str,
    parser: impl FnOnce(&str) -> T,
    part_1: fn(&U) -> i32,
    part_2: Option<fn(&U) -> i32>,
) {
    let mut start = Instant::now();
    let parsed = parser(raw_input);
    println!("Parsing took {:.3?}", start.elapsed());

    start = Instant::now();
    let part_1_sol = part_1(parsed.borrow());
    println!("Part 1: {} (took {:.3?})", part_1_sol, start.elapsed());

    let Some(f) = part_2 else {
        return;
    };

    start = Instant::now();
    let part_2_sol = f(parsed.borrow());
    println!("Part 2: {} (took {:.3?})", part_2_sol, start.elapsed());
}

#[macro_export]
macro_rules! solve {
    ($raw:expr, $parser:expr, $p1:expr) => {
        solve($raw, $parser, $p1, None)
    };

    ($raw:expr, $parser:expr, $p1:expr, $p2:expr) => {
        solve($raw, $parser, $p1, Some($p2))
    };
}
