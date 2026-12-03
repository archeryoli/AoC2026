use itertools::Itertools;

fn width_height(input: &str) -> (u64, u64) {
    let vec = input.lines().collect_vec();
    let height = vec.len();
    let width = vec.first().unwrap_or(&"").len();

    (width as u64, height as u64)
}

fn part1(input: &str) -> u64 {
    let x = width_height(input);
    println!("{}x{}", x.0, x.1);
    0
}

fn part2(input: &str) -> u64 {
    0
}

fn main() {
    let input = aoc::input(3);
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
