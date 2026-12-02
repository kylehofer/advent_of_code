#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[allow(unused_imports)]
use aoc2026::prelude::*;
use aoc2026::xor_swap;
use memchr::memchr;

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

pub fn part1(input: &str) -> u64 {
    let bytes = input.as_bytes();

    let max_size = memchr(b'\n', bytes).unwrap_or(input.len());
    let mut numbers: Vec<u64> = vec![0; 10_usize.pow(max_size as u32)];

    let mut largest_array: Vec<(u64, u64)> = vec![(u64::MIN, 0); 3];

    let mut smallest = u64::MIN;

    let mut current: usize = 0;
    let mut has_digits = false;

    for &byte in bytes {
        if byte.is_ascii_digit() {
            current = current * 10 + (byte - b'0') as usize;
            has_digits = true;
        } else if byte == b'\n' {
            if has_digits {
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
                    smallest = largest_array[2].0;
                }

                current = 0;
                has_digits = false;
            }
        }
    }

    // Push the last number if the file didn't end with a trailing newline
    if has_digits {
        numbers[current] += 1;
        let count = numbers[current];
        let last = current as u64;

        if count > smallest {
            let index = largest_array.iter().position(|&x| x.1 == last);
            if let Some(index) = index {
                largest_array[index] = (count, last);
            } else {
                let index = largest_array.iter().position(|&x| x.0 < count);

                if let Some(index) = index {
                    if index < 2 {
                        largest_array[index..3].rotate_right(1);
                    }
                    largest_array[index] = (count, last);
                }
            }
        }
    }

    largest_array.into_iter().fold(1, |acc, e| acc * e.1)
}

pub fn part2(input: &str) -> u64 {
    let bytes = input.as_bytes();

    let max_size = memchr(b'\n', bytes).unwrap_or(input.len());
    let mut numbers: Vec<u64> = vec![0; 10_usize.pow(max_size as u32)];
    let mut current: usize = 0;
    let mut has_digits = false;

    for &byte in bytes {
        if byte.is_ascii_digit() {
            current = current * 10 + (byte - b'0') as usize;
            has_digits = true;
        } else if byte == b'\n' {
            if has_digits {
                numbers[current] += 1;

                current = 0;
                has_digits = false;
            }
        }
    }

    if has_digits {
        numbers[current] += 1;
    }

    let mut indexed: Vec<_> = numbers
        .iter()
        .enumerate()
        .filter(|&(_index, &count)| count > 0)
        .collect();

    indexed.sort_by_key(|&(_index, count)| count);

    indexed[0..3]
        .into_iter()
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
