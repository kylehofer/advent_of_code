#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[allow(unused_imports)]
use aoc2026::prelude::*;

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);
use aoc2026::find_first;

pub fn part1(input: &str) -> u64 {
    let bytes = input.as_bytes();

    let mut current = 0;
    let mut total: u64 = 0;

    const LOOKUP_TABLE: [i32; (b'y' as usize) + 1]  = {
        let mut buffer = [0; (b'y' as usize) + 1];
        buffer[b'r' as usize] = 0;
        buffer[b'o' as usize] = 1;
        buffer[b'y' as usize] = 2;
        buffer[b'g' as usize] = 3;
        buffer[b'b' as usize] = 4;
        buffer[b'v' as usize] = 5;
        buffer
    };

    for &byte in bytes {
        //roygbv
        let next = LOOKUP_TABLE[byte as usize];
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
    let mut total = (bytes.len() * 6) as u64;

    if find_first(b'o', bytes).unwrap_or(0) > 0 {
        // has o
        total -= 5;
    } else if find_first(b'y', bytes).unwrap_or(0) > 0 {
        // has y
        total -= 4;
    } else if find_first(b'g', bytes).unwrap_or(0) > 0 {
        // has g
        total -= 3;
    } else if find_first(b'b', bytes).unwrap_or(0) > 0 {
        // has b
        total -= 2;
    } else if find_first(b'v', bytes).unwrap_or(0) > 0 {
        // has v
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
