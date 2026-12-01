use std::cmp::Reverse;

use itertools::Itertools;
use rustc_hash::FxHashMap;

fn base<F, K>(input: &str, f: F) -> u64
where
    F: FnMut(&(usize, i64)) -> K,
    K: Ord,
{
    input
        .lines()
        .filter_map(|l| l.trim().parse::<usize>().ok())
        .fold([0; 1000], |mut p, c| {
            p[c] += 1_i64;
            p
        })
        .into_iter()
        .enumerate()
        .filter(|f| f.1 > 0)
        .k_largest_by_key(3, f)
        .map(|(k, _)| k as u64)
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
