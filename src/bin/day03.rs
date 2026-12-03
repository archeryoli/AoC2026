use itertools::Itertools;

fn width_height(input: &str) -> (usize, usize) {
    let vec = input.lines().collect_vec();
    let height = vec.len();
    let width = vec.first().unwrap_or(&"").len();

    (width, height)
}

fn normalize_input(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .collect_vec()
        .into_iter()
        .map(|line| line.chars().collect_vec())
        .collect_vec()
}

fn part1(input: &str) -> u64 {
    let (width, height) = width_height(input);
    let square = normalize_input(input);
    let mut count = 0;
    // i: square size
    for i in 2..=width {
        println!("{i}");
        // x: offset x
        for x in 0..=(width - i) {
            // y: offset y
            for y in 0..=(height - i) {
                let p1 = square.get(y).unwrap().get(x).unwrap();
                let p2 = square.get(y).unwrap().get(x + i - 1).unwrap();
                let p3 = square.get(y + i - 1).unwrap().get(x).unwrap();
                let p4 = square.get(y + i - 1).unwrap().get(x + i - 1).unwrap();

                if p1 == &'#' && p2 == &'#' && p3 == &'#' && p4 == &'#' {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(input: &str) -> u64 {
    let (width, height) = width_height(input);
    let square = normalize_input(input);

    let mut count = 0;

    // i: square size
    for i in 2..=width {
        // rot: rotation. musst be smaller than width - 1
        // example i=3: should only check 0 (base rotation) 1 (rotated by 1 == 45 °)
        for rot in 0..(i - 1) {
            // x: offset x
            for x in 0..=(width - i) {
                // y: offset y
                for y in 0..=(height - i) {
                    let points = [
                        (y, x + rot),
                        (y + rot, x + i - 1),
                        (y + i - 1, x + i - 1 - rot),
                        (y + i - 1 - rot, x),
                    ];
                    let res = points.map(|(yi, xi)| square.get(yi).and_then(|l| l.get(xi)));

                    if res.iter().all(|c| c.is_some_and(|c| c == &'#')) {
                        count += 1
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let input = aoc::input(3);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = ".#...
....#
.....
#....
...#.";

    #[test]
    fn p1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn p2() {
        assert_eq!(part2(EXAMPLE), 1);
    }
}
