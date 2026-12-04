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

    /*
     * Bit the bullet and decided to load the entire grid
     * I am attempting to reduce my heap size by storing in the minimal
     * sizes required.
     * u8 for trees in a line (max position 141)
     * u16 for line/start ends in buffer (max position 141*141=19881)
     */
    let mut trees: Vec<u8> = Vec::with_capacity(total_length);
    let mut starts: Vec<u16> = Vec::with_capacity(lines + 1);
    starts.push(0);
    for row in bytes.chunks(line_width) {
        trees.extend(read_chars_iter(b'#', row).map(|position| position as u8));
        starts.push(trees.len() as u16);
    }

    let mut total = 0;

    let mut y_offset = 0;

    let get_line = |index: usize| &trees[starts[index] as usize..starts[index + 1] as usize];

    for y in 0..(lines - 1) {
        let line_buffer = get_line(y);

        line_buffer.iter().for_each(|&first| {
            if first as usize == (lines - 1) {
                return;
            }

            /*
             * Diagonal and Square Check
             * I slowly rotate the square by moving rotate (down)
             * and then I grab the line of that row
             * I only iterate over trees on that line after my current
             * tree. Then checking for squares from those two values
             */
            let mut rotation_offset = y_offset;
            for rotation in 0..(first as usize + 1).min(lines - y) {
                let rotation_line = if rotation > 0 {
                    get_line(y + rotation)
                } else {
                    line_buffer // No rotation, use the current line
                };

                for &second in
                    &rotation_line[rotation_line.partition_point(|&position| position <= first)..]
                {
                    let x_offset = (second - first) as usize;
                    if (rotation + y + x_offset) >= lines {
                        break;
                    }

                    let x_offset_height = x_offset * line_width;

                    if bytes[first as usize - rotation + (x_offset_height + y_offset)] == ASSERTION
                        && bytes[first as usize + x_offset - rotation
                            + (x_offset_height + rotation_offset)]
                            == ASSERTION
                    {
                        total += 1;
                    }
                }
                rotation_offset += line_width;
            }
        });
        y_offset += line_width;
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
