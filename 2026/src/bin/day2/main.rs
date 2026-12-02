#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[allow(unused_imports)]
use aoc2026::prelude::*;

use memchr::memchr;

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

pub fn part1(input: &str) -> u64 {
    let bytes = input.as_bytes();

    let mut current = 0;
    let mut total: u64 = 0;

    for &byte in bytes {
        //roygbv
        let next = match byte {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => return total,
        };
        let difference = next - current;
        // Branchless check for allowing the loop back
        let calced = (difference + (6 * (difference <= 0) as i32)) as u64;
        total += calced;
        current = next;
    }
    total
}

pub fn part2(input: &str) -> u64 {
    let bytes = input.as_bytes();

    /*
     * The trick for part 2 is that if you have a perfect run, your total would be 6 * len
     * However, if you contain other colours, that is when you lose a value for each jump
     * Each individual jump doesn't matter, and the end colour is what matters
     * See the truth table below of the start/end colour and the values that change
     *  rv = 12 - 1
     *  rb = 12 - 2
     *  rg = 12 - 3
     *  ry = 12 - 4
     *  ro = 12 - 5
     *
     * So you reverse your check and start with seeing if you had any o's, then you remove 5 from your total
     * It doesn't matter if there were any other colours as you need to traverse all the colours to get to o
     */
    let has_o = memchr(b'o', bytes).unwrap_or(0);
    let has_y = memchr(b'y', bytes).unwrap_or(0);
    let has_g = memchr(b'g', bytes).unwrap_or(0);
    let has_b = memchr(b'b', bytes).unwrap_or(0);
    let has_v = memchr(b'v', bytes).unwrap_or(0);

    let mut total = (bytes.len() * 6) as u64;

    if has_o > 0 {
        total -= 5;
    } else if has_y > 0 {
        total -= 4;
    } else if has_g > 0 {
        total -= 3;
    } else if has_b > 0 {
        total -= 2;
    } else if has_v > 0 {
        total -= 1;
    }

    total
}

// Laptop only: ./aoc.sh test N
#[cfg(test)]
mod tests {
    #[allow(unused_imports)] // the benchmarks compile this module without the tests
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(TEST), 11);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST), 31);
    }

    // Fill in once your answers are accepted, so refactors can't break them.
    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), 3582);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 5695);
    }
}
