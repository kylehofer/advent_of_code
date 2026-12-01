use aoc2025::utils;

const DAY_IDENTIFIER: utils::Day = utils::Day::Day6;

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
    return 0;
}

pub fn part2(input: &str) -> u32 {
    return 0;
}
