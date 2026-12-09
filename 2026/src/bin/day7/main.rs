#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

use core::{mem, str::Chars};

#[allow(unused_imports)]
use aoc2026::prelude::*;
#[allow(unused_imports)]
use aoc2026::{read_until_signed_integer, str_to_u64, u64_to_str};

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

type Point = (i32, i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Location {
    Between((u64, u64)),
    From((i32, i32, u64)),
}

impl Location {
    fn solve(&self, a: Point, b: Point) -> Point {
        match self {
            Location::Between(_) => ((a.0 + b.0) / 2, (a.1 + b.1) / 2),
            Location::From(_) => (b.0 + a.0, b.1 + a.1),
        }
    }
}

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

type Knowns = HashMap<u64, Point>;
type Unknowns = HashMap<u64, Vec<Location>>;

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

        let mut char = '\0';
        for c in char_iter.by_ref() {
            match c {
                'a' => {
                    let mut x = 0;
                    let mut y = 0;
                    read_until_signed_integer(&mut char_iter, &mut x);
                    char = read_until_signed_integer(&mut char_iter, &mut y);
                    knowns.insert(id, (x, y));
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

                    unknowns
                        .entry(id)
                        .or_default()
                        .push(Location::Between((first.min(second), first.max(second))));
                    break;
                }
                '+' | '-' => {
                    let mut x = 0;
                    let mut y = 0;
                    let mut from = 0;

                    read_until_signed_integer(&mut char_iter, &mut x);
                    // Because of the above we might have missed the minus
                    if c == '-' {
                        x = -x;
                    }
                    // This one catches the sign
                    read_until_signed_integer(&mut char_iter, &mut y);
                    // Skipping "from "
                    char_iter.nth(4);
                    char = read_id(&mut char_iter, &mut from);
                    unknowns
                        .entry(id)
                        .or_default()
                        .push(Location::From((x, y, from)));
                    break;
                }
                _ => {}
            }
        }

        if char == '\0' {
            break;
        }
    }
    (knowns, unknowns)
}

pub fn part1(input: &str) -> (i32, i32) {
    const SHOVEL: u64 = str_to_u64("SHOVEL");
    let target = SHOVEL;

    let (mut knowns, unknowns) = read_locations(input);

    // Ids to try this round / next round
    let mut starts: HashSet<u64> = HashSet::new();
    let mut next_starts: HashSet<u64> = HashSet::new();

    starts.insert(target);

    while !starts.is_empty() && !knowns.contains_key(&target) {
        for &id in &starts {
            if knowns.contains_key(&id) {
                continue;
            }
            for location in &unknowns[&id] {
                match *location {
                    Location::Between((x, y)) => match (knowns.get(&x), knowns.get(&y)) {
                        (Some(a), Some(b)) => {
                            knowns.insert(id, location.solve(*a, *b));
                            break;
                        }
                        (a, b) => {
                            if a.is_none() {
                                next_starts.insert(x);
                            }
                            if b.is_none() {
                                next_starts.insert(y);
                            }
                            next_starts.insert(id);
                        }
                    },
                    Location::From((dx, dy, from)) => match knowns.get(&from) {
                        Some(b) => {
                            knowns.insert(id, location.solve((dx, dy), *b));
                            break;
                        }
                        None => {
                            next_starts.insert(from);
                            next_starts.insert(id);
                        }
                    },
                };
            }
        }

        mem::swap(&mut starts, &mut next_starts);
        next_starts.clear();
    }

    knowns.get(&target).copied().unwrap_or((0, 0))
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
        assert_eq!(part1(TEST), (10185, 13797));
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST), 0);
    }

    // Fill in once your answers are accepted, so refactors can't break them.
    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), (15286, 14726));
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 0);
    }
}
