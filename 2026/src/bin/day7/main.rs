#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

use core::str::Chars;

#[allow(unused_imports)]
use aoc2026::prelude::*;
use aoc2026::read_until_signed_integer;

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

type Point = (i32, i32);

#[derive(Debug)]
enum Location {
    At(Point),
    Between((u64, u64)),
    From((i32, i32, u64)),
}

// Packs the raw bytes of an id into a u64, consuming the trailing separator
#[inline(always)]
fn read_id(input: &mut Chars<'_>, out: &mut u64) -> char {
    for c in input {
        match c {
            'A'..='Z' => {
                *out = (*out << 8) | c as u64;
            }
            _ => return c,
        }
    }
    '\0'
}

type Knowns = HashMap<u64, Vec<Point>>;
type Unknowns = HashMap<u64, Vec<Location>>;

// Returns (knowns, unknowns): "at" locations are known, "between" and "from" are unknown
fn read_locations(input: &str) -> (Knowns, Unknowns) {
    let mut char_iter = input.chars();

    let mut knowns: Knowns = HashMap::new();
    let mut unknowns: Unknowns = HashMap::new();

    loop {
        let mut id = 0;
        read_id(&mut char_iter, &mut id);

        if id == 0 {
            break;
        }

        let mut location = None;
        let mut char = '\0';
        for c in char_iter.by_ref() {
            match c {
                'a' => {
                    let mut x = 0;
                    let mut y = 0;
                    read_until_signed_integer(&mut char_iter, &mut x);
                    char = read_until_signed_integer(&mut char_iter, &mut y);
                    location = Some(Location::At((x, y)));
                    break;
                }
                'b' => {
                    let mut first = 0;
                    let mut second = 0;
                    // Skipping "etween "
                    char_iter.nth(6);
                    read_id(&mut char_iter, &mut first);
                    // Skipping "and "
                    char_iter.nth(3);
                    char = read_id(&mut char_iter, &mut second);
                    location = Some(Location::Between((first, second)));
                    break;
                }
                '+' | '-' => {
                    let mut x = 0;
                    let mut y = 0;
                    let mut from = 0;
                    // The sign has already been consumed, so apply it here
                    read_until_signed_integer(&mut char_iter, &mut x);
                    if c == '-' {
                        x = -x;
                    }
                    read_until_signed_integer(&mut char_iter, &mut y);
                    // Skipping "from "
                    char_iter.nth(4);
                    char = read_id(&mut char_iter, &mut from);
                    location = Some(Location::From((x, y, from)));
                    break;
                }
                _ => {}
            }
        }

        let Some(location) = location else {
            break;
        };

        match location {
            Location::At(point) => knowns.entry(id).or_default().push(point),
            _ => unknowns.entry(id).or_default().push(location),
        }

        if char == '\0' {
            break;
        }
    }
    (knowns, unknowns)
}

pub fn part1(input: &str) -> u64 {
    let (knowns, unknowns) = read_locations(input);
    let _ = (knowns, unknowns);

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
