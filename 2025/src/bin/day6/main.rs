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

enum Operators {
    Multiply,
    Add,
}

struct Calculation {
    value: u64,
    operator: Operators,
}

pub fn part1(input: &str) -> u64 {
    let mut x: u64 = 0;

    let mut calculations: Vec<Calculation> = Vec::new();

    let mut iter = input.lines().rev();

    let first = iter.next();

    match first {
        Some(operation_line) => {
            for c in operation_line.chars() {
                match c {
                    '*' => {
                        calculations.push(Calculation {
                            value: 1,
                            operator: Operators::Multiply,
                        });
                    }
                    '+' => {
                        calculations.push(Calculation {
                            value: 0,
                            operator: Operators::Add,
                        });
                    }
                    _ => {}
                }
            }
        }
        None => {}
    }

    for line in iter {
        let mut index = 0;
        for c in line.chars() {
            match c {
                '0'..='9' => {
                    x = (x * 10) + (c.to_digit(10).unwrap() as u64);
                }
                _ => {
                    if x > 0 {
                        let calculation = &mut calculations[index];
                        match calculation.operator {
                            Operators::Add => calculation.value += x,
                            Operators::Multiply => calculation.value *= x,
                        }
                        index += 1;
                        x = 0;
                    }
                }
            }
        }
        if x > 0 {
            let calculation = &mut calculations[index];
            match calculation.operator {
                Operators::Add => calculation.value += x,
                Operators::Multiply => calculation.value *= x,
            }
            x = 0;
        }
    }

    return calculations
        .iter()
        .fold(0, |acc, calculation| acc + calculation.value);
}

struct ColumnCalculation {
    values: Vec<u64>,
    operator: Operators,
    size: usize,
}

pub fn part2(input: &str) -> u64 {
    let mut calculations: Vec<ColumnCalculation> = Vec::new();

    let first = input.lines().rev().next();
    match first {
        Some(operation_line) => {
            let mut last: char = ' ';
            let mut size: usize = 0;
            for c in operation_line.chars() {
                match c {
                    '*' | '+' => {
                        match last {
                            '*' => {
                                calculations.push(ColumnCalculation {
                                    values: vec![0; size],
                                    operator: Operators::Multiply,
                                    size: size + 1,
                                });
                                size = 0;
                            }
                            '+' => {
                                calculations.push(ColumnCalculation {
                                    values: vec![0; size],
                                    operator: Operators::Add,
                                    size: size + 1,
                                });
                                size = 0;
                            }
                            _ => {}
                        }
                        last = c;
                    }
                    _ => {
                        size += 1;
                    }
                }
            }
            size += 1;
            match last {
                '*' => {
                    calculations.push(ColumnCalculation {
                        values: vec![0; size],
                        operator: Operators::Multiply,
                        size: size + 1,
                    });
                }
                '+' => {
                    calculations.push(ColumnCalculation {
                        values: vec![0; size],
                        operator: Operators::Add,
                        size: size + 1,
                    });
                }
                _ => {}
            }
        }
        None => {}
    }

    for line in input.lines() {
        let mut column_index = 0;
        let mut value_index = 0;
        let mut remaining = calculations[0].size;

        for c in line.chars() {
            match c {
                '0'..='9' => {
                    let value = &mut calculations[column_index].values[value_index];

                    *value = (*value * 10) + (c.to_digit(10).unwrap() as u64);

                    value_index += 1;
                    remaining -= 1;
                }
                ' ' => {
                    remaining -= 1;
                    if remaining == 0 {
                        column_index += 1;
                        value_index = 0;
                        remaining = calculations[column_index].size;
                    } else {
                        value_index += 1;
                    }
                }
                '*' | '+' => {
                    break;
                }
                _ => {}
            }
        }
    }

    return calculations.iter().fold(0, |acc, calculation| {
        acc + match calculation.operator {
            Operators::Add => calculation.values.iter().sum::<u64>(),
            Operators::Multiply => calculation.values.iter().product::<u64>(),
        }
    });
}
