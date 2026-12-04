#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[allow(unused_imports)]
use aoc2026::prelude::*;
use aoc2026::{find_first, read_chars_iter};

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

pub fn part1(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let total_length = bytes.len();

    let line_width = find_first(b'\n', bytes).unwrap_or(0) + 1;
    // It's a square
    let lines = line_width - 1;

    assert!(line_width > 0);
    const ASSERTION: u8 = b'#';
    let mut line_buffer: Vec<usize> = Vec::with_capacity(line_width);

    let mut total = 0;

    for y in 0..(lines - 1) {
        let start = y * line_width;
        let end = (start + line_width - 1).min(total_length);
        let line = &bytes[start..end];

        line_buffer.clear();
        line_buffer.extend(read_chars_iter(b'#', line));

        line_buffer.iter().enumerate().for_each(|(index, &first)| {
            for &second in &line_buffer[index + 1..] {
                let difference = second - first;
                if difference + y >= lines {
                    break;
                }
                let next_y = ((second - first) + y) * line_width;
                if bytes[next_y + first] == ASSERTION && bytes[next_y + second] == ASSERTION {
                    total += 1;
                }
            }
        });
    }

    total
}

pub fn part2(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let total_length = bytes.len();

    let line_width = find_first(b'\n', bytes).unwrap_or(0) + 1;

    // It's a square
    let lines = line_width - 1;

    assert!(line_width > 0);
    const ASSERTION: u8 = b'#';
    let mut line_buffer: Vec<usize> = Vec::with_capacity(line_width);

    let mut total = 0;

    for y in 0..(lines - 1) {
        let start = y * line_width;
        let end = (start + line_width - 1).min(total_length);
        let line = &bytes[start..end];

        line_buffer.clear();
        line_buffer.extend(read_chars_iter(b'#', line));

        line_buffer.iter().enumerate().for_each(|(index, &first)| {
            if first == (lines - 1) {
                return;
            }

            // Square check
            for &second in &line_buffer[index + 1..] {
                let difference = second - first;
                if difference + y >= lines {
                    break;
                }
                let next_y = ((second - first) + y) * line_width;
                if bytes[next_y + first] == ASSERTION && bytes[next_y + second] == ASSERTION {
                    total += 1;
                }
            }

            /*
             * Diagonal Check
             * I slowly rotate the square by moving rotate (down)
             * and then moving the x_offset (right)
             * I calculate the new positions based off those values
             * while also doing some filtering
             */
            for rotation in 1..(first + 1).min(lines - y) {
                let rotation_offset = rotation + y;
                for x_offset in 1..(lines - first) {
                    let y_bottom = x_offset + rotation_offset;
                    if y_bottom >= lines {
                        break;
                    }

                    if bytes[x_offset + first + (rotation_offset * line_width)] == ASSERTION
                        && bytes[first - rotation + ((x_offset + y) * line_width)] == ASSERTION
                        && bytes[first + x_offset - rotation + (y_bottom * line_width)] == ASSERTION
                    {
                        total += 1;
                    }
                }
            }
        });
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
        assert_eq!(part1(TEST), 91);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST), 196);
    }

    // Fill in once your answers are accepted, so refactors can't break them.
    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), 427);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 2675);
    }
}
