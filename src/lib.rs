use std::{fmt::Display, time::Instant};

pub fn solve<'a, T, U: Display, V: Display>(
    raw_input: &'a str,
    parser: impl FnOnce(&'a str) -> T,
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

#[macro_export]
macro_rules! debug_write {
    ($writer:expr, $fmt:literal $(,)?) => {{
        $crate::debug_write!($writer, format_args!($fmt));
    }};

    ($writer:expr, $msg:expr $(,)?) => {{
        #[cfg(debug_assertions)]
        {
            let msg = $msg;
            print!("{}", msg);
            write!($writer, "{}", msg).unwrap();
        }
    }};

    ($writer:expr, $($arg:tt)*) => {{
        #[cfg(debug_assertions)]
        {
            let msg = format!($($arg)*);
            print!("{}", msg);
            write!($writer, "{}", msg).unwrap();
        }
    }};
}

#[macro_export]
macro_rules! debug_writeln {
    ($writer:expr $(,)?) => {{
        #[cfg(debug_assertions)]
        {
            println!();
            writeln!($writer).unwrap();
        }
    }};

    ($writer:expr, $fmt:literal $(,)?) => {{
        $crate::debug_writeln!($writer, format_args!($fmt));
    }};

    ($writer:expr, $msg:expr $(,)?) => {{
        #[cfg(debug_assertions)]
        {
            let msg = $msg;
            println!("{}", msg);
            writeln!($writer, "{}", msg).unwrap();
        }
    }};

    ($writer:expr, $($arg:tt)*) => {{
        #[cfg(debug_assertions)]
        {
            let msg = format!($($arg)*);
            println!("{}", msg);
            writeln!($writer, "{}", msg).unwrap();
        }
    }};
}

#[macro_export]
macro_rules! tree_prefix {
    (@branch mid)  => { "├ " };
    (@branch line) => { "│ " };
    (@branch end)  => { "└ " };
    (@branch gap)  => { "  " };

    // String literal with optional implicit format argument capture
    ($depth:expr, $branch:ident, $fmt:literal $(,)?) => {{
        $crate::tree_prefix!($depth, $branch, format_args!($fmt))
    }};

    // Single expression
    ($depth:expr, $branch:ident, $msg:expr $(,)?) => {{
        let depth: usize = $depth;

        format!(
            "{}{}{}",
            "│ ".repeat(depth.saturating_sub(1)),
            $crate::tree_prefix!(@branch $branch),
            $msg
        )
    }};

    // Format string with explicit arguments
    ($depth:expr, $branch:ident, $($arg:tt)+) => {{
        $crate::tree_prefix!($depth, $branch, format_args!($($arg)+))
    }};
}
