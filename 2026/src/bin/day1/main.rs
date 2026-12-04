#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[allow(unused_imports)]
use aoc2026::prelude::*;
use aoc2026::{find_first, swar4};

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

/**
 * Fast loading 1-SWAR_SIZE digit numbers using wanna be simd
 */
#[inline(always)]
pub fn part1_process(
    current: usize,
    smallest: u64,
    largest_array: &mut [(u64, u64); 3],
    numbers: &mut [u64],
) -> u64 {
    numbers[current] += 1;
    let count = numbers[current];
    let last = current as u64;

    if count > smallest {
        let index = largest_array.iter().position(|&x| x.1 == last);
        if let Some(index) = index {
            largest_array[index] = (count, last);
            if index > 0 && largest_array[index - 1].0 < count {
                largest_array.swap(index, index - 1);
            }
        } else {
            let index = largest_array.iter().position(|&x| x.0 < count);

            if let Some(index) = index {
                if index < 2 {
                    largest_array[index..3].rotate_right(1);
                }
                largest_array[index] = (count, last);
            }
        }
        return largest_array[2].0;
    }
    smallest
}

const SWAR_SIZE: usize = 4;
const BYTE_BITS: usize = 8;

pub fn part1(input: &str) -> u64 {
    let bytes = input.as_bytes();

    let max_size: usize = find_first(b'\n', bytes).unwrap_or(input.len());
    let mut numbers: Vec<u64> = vec![0; 10_usize.pow(max_size as u32)];

    let mut largest_array = [(u64::MIN, 0); 3];

    let mut smallest = u64::MIN;

    let mut start = 0;
    let step = max_size + 1;
    let bit_shift = ((SWAR_SIZE - max_size) * BYTE_BITS) as u32;
    while start + SWAR_SIZE <= bytes.len() {
        let raw = u32::from_le_bytes(bytes[start..start + SWAR_SIZE].try_into().unwrap());

        smallest = part1_process(
            swar4(raw, bit_shift) as usize,
            smallest,
            &mut largest_array,
            &mut numbers,
        );

        start += step;
    }

    if start + max_size <= bytes.len() {
        let mut remaining_buffer = [0u8; SWAR_SIZE];
        remaining_buffer[..max_size].copy_from_slice(&bytes[start..start + max_size]);

        part1_process(
            swar4(u32::from_le_bytes(remaining_buffer), bit_shift) as usize,
            smallest,
            &mut largest_array,
            &mut numbers,
        );
    }

    largest_array.into_iter().fold(1, |acc, e| acc * e.1)
}

pub fn part2(input: &str) -> u64 {
    let bytes = input.as_bytes();

    let max_size = find_first(b'\n', bytes).unwrap_or(input.len());
    let mut numbers: Vec<u64> = vec![0; 10_usize.pow(max_size as u32)];

    let mut start = 0;
    let step = max_size + 1;
    let bit_shift = ((SWAR_SIZE - max_size) * BYTE_BITS) as u32;

    while start + SWAR_SIZE <= bytes.len() {
        numbers[swar4(
            u32::from_le_bytes(bytes[start..start + SWAR_SIZE].try_into().unwrap()),
            bit_shift,
        ) as usize] += 1;
        start += step;
    }

    if start + max_size <= bytes.len() {
        let mut remaining_buffer = [0u8; SWAR_SIZE];
        remaining_buffer[..max_size].copy_from_slice(&bytes[start..start + max_size]);

        numbers[swar4(u32::from_le_bytes(remaining_buffer), bit_shift) as usize] += 1;
    }

    let mut indexed: Vec<_> = numbers
        .iter()
        .enumerate()
        .filter(|&(_index, &count)| count > 0)
        .collect();

    indexed.sort_by_key(|&(_index, count)| count);

    indexed[0..3]
        .iter()
        .fold(1, |acc, &(index, _count)| acc * index as u64)
}

// Laptop only: ./aoc.sh test N
#[cfg(test)]
mod tests {
    #[allow(unused_imports)] // the benchmarks compile this module without the tests
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(TEST), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST), 193050);
    }

    // Fill in once your answers are accepted, so refactors can't break them.
    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), 289762200);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 67156852);
    }
}
