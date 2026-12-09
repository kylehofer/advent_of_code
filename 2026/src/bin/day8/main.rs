#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

use core::mem;

#[allow(unused_imports)]
use aoc2026::prelude::*;
use aoc2026::read_until_integer;

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

/**
 * Calculates the required buffer size by
 * using the formula (((n(n+1))/2)-n) > target
 * We can solve this using the quadratic equation
 * taking only positive values
 * Then we iterate up from that value until it
 * is greater than our target
 */
fn min_size_for_password(target: u64) -> (usize, usize) {
    let mut size = (1 + 8 * target).isqrt().div_ceil(2);
    while size * (size - 1) / 2 <= target {
        size += 1;
    }
    (
        (size - 1) as usize,
        (((size * (size + 1)) / 2) - size) as usize,
    )
}

/**
 * Calculates the number of iterations and size
 * of the output using the formula ((n(n+1))/2)
 * We can solve this using the quadratic equation
 * taking only positive values. We can then use that to
 * determine both the iteration and the bounds of that
 * iteration to determine whether our target exists there
 * We can then determine the source of that bit by reversing
 * the iterations to get back to the original source bit
 */
fn backwards_index_map_block(
    seed: &Vec<char>,
    password_start: usize,
    password_length: usize,
) -> Vec<char> {
    // Result buffer for output
    let mut result = vec!['\0'; password_length];
    let mut copied = 0;

    // Rotating blocks of buffers that contain
    // the required instructions for each step
    // So no recursion is needed
    // Params are: (location start, location end, result destination, should reverse)
    let mut blocks: Vec<(usize, usize, usize, bool)> = vec![(
        password_start + 1,
        password_start + password_length,
        0,
        false,
    )];
    let mut next_blocks: Vec<(usize, usize, usize, bool)> = Vec::new();

    let seed_length = seed.len();

    // Stop when we've filled our result buffer
    while copied < password_length {
        blocks
            .iter()
            .for_each(|&(start, end, destination, reverse)| {
                // Our end fits within the seed length
                // We can copy the result into the buffer
                if end <= seed_length {
                    // end is a position not a size, we need to calculate that
                    let length = end - start + 1;
                    let out = &mut result[destination..destination + length];
                    out.copy_from_slice(&seed[start - 1..end]);
                    // If we need to reverse the result for this count of iterations
                    if reverse {
                        out.reverse();
                    }
                    copied += length;
                    return;
                }

                // The start is within the seed, however the end is outside the bounds
                // we will then calculate the start -> seed_length to copy
                // Then reiterate the seed_length -> end for another iteration
                if start <= seed_length {
                    let seed_part = seed_length - start + 1;
                    let remaining = end - seed_length;
                    // Depending on the reverse is how we calculate the destination
                    // that goes into the result, and which part needs another iteration
                    let (seed_destination, remaining_destination) = if reverse {
                        (destination + remaining, destination)
                    } else {
                        (destination, destination + seed_part)
                    };

                    // slicing our result, for filling and reversing
                    let out = &mut result[seed_destination..seed_destination + seed_part];
                    out.copy_from_slice(&seed[start - 1..seed_length]);
                    if reverse {
                        out.reverse();
                    }
                    copied += seed_part;

                    // Our remaining block that needs another iteration
                    next_blocks.push((seed_length + 1, end, remaining_destination, reverse));
                    return;
                }

                // Our main calculation like for determining the position of our
                // current iteration. We use a quadratically solves formula
                // based off (n(n+1))/2
                let difference = start - seed_length;
                // Calculating the "iteration" that fits the position of start
                let next_target = (8 * difference - 1).isqrt().div_ceil(2);
                // The iteration is just the count, we then calculate the actual boundary
                // This should be a range where last_length < start < current_length
                let last_length = seed_length + (next_target - 1) * next_target / 2;
                let current_length = last_length + next_target;

                // Our end extends outside the boundaries of last_length
                if end > current_length {
                    // We need to split our input as the left over section will require another iteration
                    // Split into [start, current_length] and [current_length + 1, end]
                    let left = current_length - start + 1;
                    let right = end - current_length;

                    let (left_destination, right_destination) = if reverse {
                        (destination + right, destination)
                    } else {
                        (destination, destination + left)
                    };

                    // Pushing our next iteration which fits within the block
                    next_blocks.push((
                        next_target,
                        2 * next_target - (start - last_length),
                        left_destination,
                        !reverse,
                    ));

                    // Our remaining might fit in the next block, if so we can push
                    // our desired target
                    if right <= next_target + 1 {
                        let next_next_target = next_target + 1;
                        next_blocks.push((
                            2 * next_next_target - right,
                            2 * next_next_target - 1,
                            right_destination,
                            !reverse,
                        ));
                    } else {
                        // Our next block doesn't fit and will require another split
                        // We also don't cycle our reverse here
                        next_blocks.push((current_length + 1, end, right_destination, reverse));
                    }

                    return;
                }

                // The meat of the functionality, where we can calculate back through our sequence
                // to determine our source bit. As this is a reverse calculation we need to keep a reverse
                // flag to determine how we handle the original bit
                // Also there is some reversing handled here in the position as we
                // need to determine the source of the bit. The position of the nth number
                // actually comes from the end of the last block, and the last position would be
                // pos - (length - 1). So our pos is 2n - j, where j is the position we want to find
                next_blocks.push((
                    2 * next_target - (end - last_length),
                    2 * next_target - (start - last_length),
                    destination,
                    !reverse,
                ));
            });
        mem::swap(&mut blocks, &mut next_blocks);
        next_blocks.clear();
    }

    result
}

#[allow(dead_code)]
fn backwards_index_map_single(seed: &Vec<char>, password_start: usize) -> Vec<char> {
    let seed_length = seed.len();
    let mut target = password_start;

    while target >= seed_length {
        let block_target = target - seed_length;
        let mut block = ((1 + 8 * block_target).isqrt() - 1) / 2;
        let mut block_start = block * (block + 1) / 2;

        while block_start + block < block_target {
            block_start += block + 1;
            block += 1;
        }
        target = 2 * block - (block_target - block_start);
    }

    vec![seed[target]]
}

fn read_locations(input: &str) -> (usize, usize, Vec<char>) {
    let mut char_iter = input.chars();

    // Skipping "Seed: "
    char_iter.nth(5);
    let mut seed: Vec<char> = Vec::new();

    for char in char_iter.by_ref() {
        match char {
            'a'..='z' => {
                seed.push(char);
            }
            _ => {
                break;
            }
        }
    }

    let mut start = 0;
    let mut length = 0;
    read_until_integer(&mut char_iter, &mut start);
    read_until_integer(&mut char_iter, &mut length);
    (start - 1, length, seed)
}

/**
 * My original solution, that used a buffer of the correct size
 * based off the reversing of the original growth function
 * Quickly runs out of memory for part2
 */
#[allow(dead_code)]
fn part1_original(input: &str) -> String {
    let (start, length, seed) = read_locations(input);
    let (iterations, buffer_size) = min_size_for_password(start as u64);

    let mut buffer: Vec<char> = vec!['\0'; buffer_size + seed.len() + iterations];

    let seed_length = seed.len();

    buffer[..seed_length].copy_from_slice(&seed);

    // let mut copy_size = 1;
    let mut copy_offset = seed_length;

    for (copy_size, index) in (1..).zip(0..iterations) {
        let section_length = copy_size + index;
        let destination = copy_offset;
        buffer.copy_within(index..section_length, destination);
        buffer[destination..(destination + copy_size)].reverse();

        copy_offset += copy_size;
        // copy_size += 1;
    }
    let end = start + length;

    buffer
        .get(start..end)
        .map(<[char]>::to_vec)
        .unwrap_or_default()
        .into_iter()
        .collect()
}

pub fn part1(input: &str) -> String {
    let (start, length, seed) = read_locations(input);

    backwards_index_map_block(&seed, start, length)
        .into_iter()
        .collect()
}

pub fn part2(input: &str) -> String {
    let (old_start, length, seed) = read_locations(input);
    let start = old_start + 100000000000000;

    backwards_index_map_block(&seed, start, length)
        .into_iter()
        .collect()
}

// Laptop only: ./aoc.sh test N
#[cfg(test)]
mod tests {
    #[allow(unused_imports)] // the benchmarks compile this module without the tests
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(TEST), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST), "edebcaac");
    }

    // Fill in once your answers are accepted, so refactors can't break them.
    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), "gfdnbpnvpfdnvrgf");
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), "fpvnbprgndfpvbpr");
    }
}
