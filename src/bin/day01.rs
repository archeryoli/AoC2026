use std::cmp::Reverse;

use itertools::Itertools;
use rustc_hash::FxHashMap;

fn base<F, K>(input: &str, f: F) -> u64
where
    F: FnMut(&(u64, i64)) -> K,
    K: Ord,
{
    input
        .lines()
        .filter_map(|l| l.trim().parse::<u64>().ok())
        .fold(FxHashMap::default(), |mut p, c| {
            *p.entry(c).or_default() += 1_i64;
            p
        })
        .into_iter()
        .k_largest_by_key(3, f)
        .map(|v| v.0)
        .product()
}

fn part1(input: &str) -> u64 {
    base(input, |a| a.1)
}

fn part2(input: &str) -> u64 {
    base(input, |a| Reverse(a.1))
}

fn main() {
    let input = aoc::input(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
paste example here";

    #[test]
    fn p1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn p2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
