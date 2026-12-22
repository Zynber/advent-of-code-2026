use advent_of_code_2026::solve;
use itertools::Itertools;

fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut tokens = input.lines().map(|l| l.split(" ").last().unwrap());
    (
        tokens.next().unwrap(),
        tokens.next().unwrap().parse().unwrap(),
        tokens.next().unwrap().parse().unwrap(),
    )
}

fn part_1(input: &(&str, usize, usize)) -> String {
    let (seed, start, len) = input;
    let mut seed = seed.chars().collect_vec();
    let mut step = 1;

    while seed.len() < start + len {
        seed.extend(
            seed[(step - 1)..(step * 2 - 1)]
                .iter()
                .rev()
                .copied()
                .collect_vec(),
        );
        step += 1;
    }

    seed[(start - 1)..(start - 1 + len)].iter().collect()
}

// Use numbers for clarity

// Step 1:
// 12345
// ^    v
// 123451

// Step 2:
// 123451
//  ^^   vv
// 12345132

// ...

// Step 11:
// 123451325433154523153452311334523451334522545133451325451334
//           ^^^^^^^^^^^                                       vvvvvvvvvvv
// 12345132543315452315345231133452345133452254513345132545133435132545133

// Call this sequence of characters sequence $A$.
// Divide $A$ into sections and label each section by the step number that
// generated the section.
// 0     1 2  3   4    5     6      7       8        9         10         11
// 12345 1 32 543 3154 52315 345231 1334523 45133452 254513345 1325451334 35132545133

// Create a new sequence $B$ where each number $B[i]$ is the source section of the
// corresponding character in $A$.
// 00000 0 00 000 2100 32210 333221 4433322 44443332 554444333 5555444433 65555544443

// This is a sliding window that provides a reversed view into the sequence $C$
// 00000 1 22 333 4444 55555 666666 ...
// Which is just the section labels given to $A$ initially! Additionally, notice
// that the window moves by 1 and expands rightward by 1 every step. Trivially,
// the $j$-th number in section $k$ of $B$ is the $2k - j - 2$-th number of $C$
// by 0-indexing.

// Let $s$ be the length of the seed. The position $p$ of the first number in
// section $n$ can be found by

// $$f(n) = s + \frac{(n - 1)n}{2},\quad n > 0.$$

// The inverse of $f$ can be found by solving for $n$.

/* $$
\begin{align}
s + \frac{(n - 1)n}{2} &= c \\
n^2 - n - 2(c - s) &= 0 \\
n &= \frac{1}{2} + \sqrt{ \left( -\frac{1}{2} \right)^2 + 2(c - s) } = f^{-1}(p)
\end{align}
$$ */

// Negative root is rejected because $n > 0$.

// Setting $p = p + i$ where $p + i$ is the non-first number in section $n$
// would give $n \leq f^{-1}(p + i) < n + 1$. Therefore, $p + i$ belongs in
// section $\lfloor f(p + i) \rfloor$.

// Once it is known that character $A[i]$ belongs to section $n$, the sliding
// window view that $A[i]$ belongs to can be mapped to $C$, and subsequently
// the position $j$ in C referred to by $B[i]$ can also be found. Then, $A[j]$
// must be the character $A[i]$ copied from, since $C$ is equivalent to
// assigning each character in $A$ its section label.

fn sec_to_pos(n: usize, s: usize) -> usize {
    s + (n - 1) * n / 2
}

fn pos_to_sec(p: usize, s: usize) -> usize {
    if p < s {
        0
    } else {
        // Avoid floating point arithmetic
        /* $$
        \begin{align}
        \frac{1}{2} + \sqrt{ \left( -\frac{1}{2} \right)^2 + 2(c - s) } &= \frac{1}{2}\left[ 1 + \sqrt{ 4 } \sqrt{ \frac{1}{4} + 2(c - s) } \right] \\
        &= \frac{1 + \sqrt{ 1 + 8(c - s) }}{2}
        \end{align}
        $$ */
        (1 + 8 * (p - s) as u128).isqrt().div_ceil(2) as usize
    }
}

fn find_original_pos(p: usize, s: usize) -> usize {
    let sec = pos_to_sec(p, s);

    if sec == 0 {
        return p;
    };

    let sec_start_pos = sec_to_pos(sec, s);
    let pos_in_sec = p - sec_start_pos;
    let pos_in_c = 2 * sec - pos_in_sec - 2;
    find_original_pos(pos_in_c, s)
}

fn part_2(input: &(&str, usize, usize)) -> String {
    let (seed, start, len) = input;
    let seed = seed.chars().collect_vec();
    let start = start + 100000000000000 - 1;
    let s = seed.len();

    (start..(start + len))
        .map(|i| seed[find_original_pos(i, s)])
        .collect()
}

fn main() {
    const INPUT: &str = include_str!("../../inputs/08/input.txt");
    solve!(INPUT, parse_input, part_1, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = include_str!("../../inputs/08/ex.txt");
    const SOL_1: &str =
        include_str!("../../inputs/08/ex_1_sol.txt").trim_ascii();
    const SOL_2: &str =
        include_str!("../../inputs/08/ex_2_sol.txt").trim_ascii();

    #[test]
    fn test_part1() {
        assert_eq!(part_1(&parse_input(EX)), SOL_1);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part_2(&parse_input(EX)), SOL_2);
    }
}
