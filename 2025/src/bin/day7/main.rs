use aoc2025::utils;

const DAY_IDENTIFIER: utils::Day = utils::Day::Day7;

#[allow(dead_code)]
pub fn main() {
    utils::execute_day(
        DAY_IDENTIFIER,
        include_str!("test"),
        include_str!("input"),
        part1,
        part2,
    );
}

pub fn get_details() -> utils::ExecuteDetails {
    return utils::ExecuteDetails {
        day: DAY_IDENTIFIER,
        test: include_str!("test").to_string(),
        input: include_str!("input").to_string(),
    };
}

pub fn part1(input: &str) -> u32 {
    let mut iter = input.lines();

    let first = iter.next();

    let mut beams: Vec<bool>;

    match first {
        Some(start_line) => {
            beams = vec![false; start_line.len()];
            match start_line.find("S") {
                Some(index) => {
                    beams[index] = true;
                }
                None => {}
            }
        }
        None => {
            beams = Vec::new();
        }
    }

    let mut skip = true;
    let mut count: u32 = 0;

    for line in iter {
        if skip {
            skip = false;
            continue;
        }
        skip = true;
        line.chars()
            .enumerate()
            .filter(|&(_, c)| c == '^')
            .for_each(|(i, _)| {
                if beams[i] {
                    count += 1;
                    beams[i] = false;
                    beams[i - 1] = true;
                    beams[i + 1] = true;
                }
            });
    }
    return count;
}

pub fn part2(input: &str) -> u64 {
    let mut iter = input.lines();

    let first = iter.next();

    let mut beams: Vec<u64>;

    match first {
        Some(start_line) => {
            beams = vec![0; start_line.len()];
            match start_line.find("S") {
                Some(index) => {
                    beams[index] = 1;
                }
                None => {}
            }
        }
        None => {
            beams = Vec::new();
        }
    }

    let mut skip = true;

    for line in iter {
        if skip {
            skip = false;
            continue;
        }
        skip = true;
        line.chars()
            .enumerate()
            .filter(|&(_, c)| c == '^')
            .for_each(|(i, _)| {
                if beams[i] > 0 {
                    beams[i - 1] += beams[i];
                    beams[i + 1] += beams[i];
                    beams[i] = 0;
                }
            });
    }
    return beams.iter().sum();
}
