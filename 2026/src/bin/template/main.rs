#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[allow(unused_imports)]
use aoc2026::prelude::*;

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

pub fn part1(input: &str) -> u64 {
    let _ = input;

    0
}

pub fn part2(input: &str) -> u64 {
    let _ = input;
    0
}

// Laptop only: ./aoc.sh test N
#[cfg(test)]
mod tests {
    #[allow(unused_imports)] // the benchmarks compile this module without the tests
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(TEST), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST), 0);
    }

    // Fill in once your answers are accepted, so refactors can't break them.
    // #[test]
    // fn part1_input() {
    //     assert_eq!(part1(INPUT), 0);
    // }

    // #[test]
    // fn part2_input() {
    //     assert_eq!(part2(INPUT), 0);
    // }
}
