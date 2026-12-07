#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

use core::mem;

#[allow(unused_imports)]
use aoc2026::prelude::*;
use aoc2026::read_until_integer;

const MAX_LIGHTS: usize = 2027;

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

#[inline(always)]
fn add(list: &mut [u16; 4], value: u16) {
    for link in list.iter_mut() {
        if *link == 0 {
            *link = value;
            return;
        }
    }
}

fn read_grid(input: &str) -> [[u16; 4]; MAX_LIGHTS] {
    let mut char_iter = input.chars();

    let mut points = [[0; 4]; MAX_LIGHTS];

    loop {
        let mut first = 0;
        let mut second = 0;

        read_until_integer(&mut char_iter, &mut first);
        let mut char = read_until_integer(&mut char_iter, &mut second);

        add(&mut points[first as usize], second);
        add(&mut points[second as usize], first);

        while char == ',' {
            second = 0;
            char = read_until_integer(&mut char_iter, &mut second);
            add(&mut points[first as usize], second);
            add(&mut points[second as usize], first);
        }

        if char == '\0' {
            break;
        }
    }
    points
}

pub fn part1(input: &str) -> u64 {
    let grid = read_grid(input);

    let mut distances = [255u8; MAX_LIGHTS];

    let mut starts: Vec<_> = grid
        .iter()
        .enumerate()
        .filter(|(_, point)| point.iter().filter(|link| **link != 0).count() == 2)
        .map(|(index, _)| index as u16)
        .collect();

    starts.iter().for_each(|link| {
        distances[*link as usize] = 0;
    });

    let mut next_starts = vec![0u16];

    while !starts.is_empty() {
        starts
            .iter()
            .filter(|index| **index != 0)
            .for_each(|index| {
                let links = grid[*index as usize];
                let distance = distances[*index as usize] + 1;
                links.iter().for_each(|link| {
                    if distance < distances[*link as usize] {
                        next_starts.push(*link);
                        distances[*link as usize] = distance;
                    }
                });
            });

        mem::swap(&mut starts, &mut next_starts);
        next_starts.clear();
    }

    let mut max_distance = 0u32;
    for (index, &distance) in distances.iter().enumerate() {
        // Force wrapping 255 back around to 0
        // We don't actually care about the distance, and only care it's
        // the longest
        // We also combine the index/distance into a single u32 with the upper being
        // the distance hence why it will be the actual factor for size
        max_distance = max_distance.max(((distance.wrapping_add(1) as u32) << 16) | index as u32);
    }
    // extracting our index back out
    (max_distance & 0xFFFF) as u64
}

pub fn part2(input: &str) -> u64 {
    let (target, a_actual, b_actual, c_actual): (usize, (i16, i16), (i16, i16), (i16, i16)) =
        if input.len() == INPUT.len() {
            (2026, (47, 30), (29, 59), (56, 35))
        } else {
            (7, (11, 20), (10, 22), (12, 20))
        };

    let grid = read_grid(input);

    let corners: Vec<_> = grid
        .iter()
        .enumerate()
        .filter(|(_, point)| point.iter().filter(|link| **link != 0).count() == 2)
        .map(|(index, _)| index as u16)
        .collect();

    // find my two corners on the same side
    let (q, side_length, p_distances) = {
        let start = corners[0];
        let mut distances = [255u8; MAX_LIGHTS];
        let mut starts = vec![start];
        let mut next_starts = vec![0u16];

        distances[start as usize] = 0;

        while !starts.is_empty() {
            starts
                .iter()
                .filter(|index| **index != 0)
                .for_each(|index| {
                    let links = grid[*index as usize];
                    let distance = distances[*index as usize] + 1;
                    links.iter().for_each(|link| {
                        if distance < distances[*link as usize] {
                            next_starts.push(*link);
                            distances[*link as usize] = distance;
                        }
                    });
                });

            mem::swap(&mut starts, &mut next_starts);
            next_starts.clear();
        }
        // Finding the corner on
        let other = if distances[corners[1] as usize] <= distances[corners[2] as usize] {
            corners[1]
        } else {
            corners[2]
        };
        (
            other,
            distances[other as usize],
            (distances[1], distances[2], distances[3], distances[target]),
        )
    };

    let q_distances = {
        let start = q;
        let mut distances = [255u8; MAX_LIGHTS];
        let mut starts = vec![start];
        let mut next_starts = vec![0u16];

        distances[start as usize] = 0;

        while !starts.is_empty() {
            starts
                .iter()
                .filter(|index| **index != 0)
                .for_each(|index| {
                    let links = grid[*index as usize];
                    let distance = distances[*index as usize] + 1;
                    links.iter().for_each(|link| {
                        if distance < distances[*link as usize] {
                            next_starts.push(*link);
                            distances[*link as usize] = distance;
                        }
                    });
                });

            mem::swap(&mut starts, &mut next_starts);
            next_starts.clear();
        }
        (distances[1], distances[2], distances[3], distances[target])
    };

    let solve_prediction = |dp: u8, dq: u8, side_length: u8| {
        (
            (dp as i16 - dq as i16 + side_length as i16) / 2,
            (dp as i16 + dq as i16 - side_length as i16) / 2,
        )
    };

    let mut a = solve_prediction(p_distances.0, q_distances.0, side_length);
    let mut b = solve_prediction(p_distances.1, q_distances.1, side_length);
    let mut c = solve_prediction(p_distances.2, q_distances.2, side_length);
    let mut target = solve_prediction(p_distances.3, q_distances.3, side_length);

    let is_fit = |a: (i16, i16), b: (i16, i16), c: (i16, i16)| {
        a.0 - a_actual.0 == b.0 - b_actual.0
            && b.0 - b_actual.0 == c.0 - c_actual.0
            && a.1 - a_actual.1 == b.1 - b_actual.1
            && b.1 - b_actual.1 == c.1 - c_actual.1
    };

    let horizontal_reflection = |point: (i16, i16)| (-point.0, point.1);
    let vertical_reflection = |point: (i16, i16)| (point.0, -point.1);

    let swap = |point: (i16, i16)| (point.1, point.0);

    for do_hori in [false, true] {
        for do_vert in [false, true] {
            for do_swap in [false, true] {
                if do_vert {
                    a = vertical_reflection(a);
                    b = vertical_reflection(b);
                    c = vertical_reflection(c);
                    target = vertical_reflection(target);
                }
                if do_hori {
                    a = horizontal_reflection(a);
                    b = horizontal_reflection(b);
                    c = horizontal_reflection(c);
                    target = horizontal_reflection(target);
                }
                if do_swap {
                    a = swap(a);
                    b = swap(b);
                    c = swap(c);
                    target = swap(target);
                }

                if is_fit(a, b, c) {
                    // println!("FOUND IT!: {target:?}");
                    return (((a_actual.0 - a.0) + target.0) * 100 + ((a_actual.1 - a.1) + target.1))
                        as u64;
                }
            }
        }
    }

    0
}

// Laptop only: ./aoc.sh test N
#[cfg(test)]
mod tests {
    #[allow(unused_imports)] // the benchmarks compile this module without the tests
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(TEST), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST), 1222);
    }

    // Fill in once your answers are accepted, so refactors can't break them.
    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), 700);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 3450);
    }
}
