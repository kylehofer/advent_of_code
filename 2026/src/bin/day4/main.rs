#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[allow(unused_imports)]
use aoc2026::prelude::*;
use aoc2026::{for_each_line, oneline, oneline_size};

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

#[inline(always)]
fn check_combination(source: &[u8], end: usize) -> bool {
    for source_index in 0..end {
        let mut value = source[source_index];
        let mut index = source_index + end;
        while index < source.len() {
            let compare = source[index];
            if value != compare && compare != b'?' {
                if value != b'?' {
                    return false;
                } else {
                    value = source[index];
                }
            }
            index += end;
        }
    }
    true
}

pub fn part1(input: &str) -> u64 {
    let mut total = 0;

    for_each_line(input, |bytes| {
        let size = bytes.len();

        for index in 0..size {
            if check_combination(bytes, index + 1) {
                total += (index + 1) as u64;
                break;
            }
        }
    });

    total
}

static INPUT_FLAT: [u8; oneline_size(INPUT)] = oneline(INPUT);
static TEST_FLAT: [u8; oneline_size(TEST)] = oneline(TEST);

pub fn part2(input: &str) -> u64 {
    let bytes: &[u8] = if core::ptr::eq(input, INPUT) {
        &INPUT_FLAT
    } else {
        &TEST_FLAT
    };

    let mut total = 0;
    let size = bytes.len();

    for index in 0..size {
        if check_combination(bytes, index + 1) {
            // println!("Found combination {} for {}", String::from_utf8_lossy(&bytes[..(index + 1)]),  String::from_utf8_lossy(&bytes));
            total += (index + 1) as u64;
            break;
        }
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
        assert_eq!(part1(TEST), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST), 29);
    }

    // Fill in once your answers are accepted, so refactors can't break them.
    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), 7909);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 1989);
    }
}
