use itertools::Itertools;

use crate::Checkpoint::{Blue, Green, Orange, Red, Violet, Yellow};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Checkpoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Checkpoint {
    fn distance_to(&self, other: &Checkpoint) -> i8 {
        let r = (6 + ((*other as i8) - (*self as i8))) % 6;
        if r == 0 { 6 } else { r }
    }

    fn from_char(char: char) -> Option<Self> {
        match char {
            'r' => Some(Red),
            'o' => Some(Orange),
            'y' => Some(Yellow),
            'g' => Some(Green),
            'b' => Some(Blue),
            'v' => Some(Violet),
            _ => None,
        }
    }
}

fn part1(input: &str) -> u64 {
    input
        .chars()
        .filter_map(Checkpoint::from_char)
        .fold((0, Red), |(sum, prev_check), c| {
            (sum + (prev_check.distance_to(&c) as u64), c)
        })
        .0
}

fn part2(input: &str) -> u64 {
    input
        .chars()
        .filter_map(Checkpoint::from_char)
        .sorted_by_key(|f| ((-(*f as i8)) + 6) % 6)
        .fold((0, Red), |(sum, prev_check), c| {
            (sum + (prev_check.distance_to(&c) as u64), c)
        })
        .0
}

fn main() {
    let input = aoc::input(2);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "roygbvroygbvroygbv";

    #[test]
    fn p1() {
        assert_eq!(part1(EXAMPLE), 35);
    }

    #[test]
    fn p2() {
        assert_eq!(part2(EXAMPLE), 103);
    }
}
