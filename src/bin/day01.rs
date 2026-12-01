use std::{collections::HashMap, hash::RandomState, ops::Add};

use itertools::Itertools;
use rustc_hash::FxHashMap;

fn base(input: &str) -> Vec<(String, i64)> {
    let rows = input.split("\n").collect::<Vec<_>>();

    let s = RandomState::new();

    rows.iter()
        .fold(HashMap::with_hasher(s), |mut p: HashMap<String, i64>, c| {
            if !c.trim().is_empty() {
                *p.entry(c.to_owned().to_owned()).or_default() += 1_i64;
            }
            p
        })
        .into_iter()
        .collect::<Vec<(String, i64)>>()
}

fn part1(input: &str) -> u64 {
    let mut i = base(input);
    i.sort_by_key(|a| -a.1);

    i.iter()
        .take(3)
        .map(|v| v.0.parse().unwrap_or(1))
        .product::<u64>()
}

fn part2(input: &str) -> u64 {
    let mut i = base(input);

    i.sort_by_key(|a| a.1);

    i.iter()
        .take(3)
        .map(|v| v.0.parse().unwrap_or(1))
        .product::<u64>()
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
