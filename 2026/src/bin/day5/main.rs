#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

use core::mem;

#[allow(unused_imports)]
use aoc2026::prelude::*;

aoc2026::aoc_main!(include_str!("test"), include_str!("input"), part1, part2);

enum ReadState {
    Filler,
    Instruction,
}
#[derive(Debug)]
enum Instructions {
    Backspace,
    Octal,
    Push(u16),
    Multiply(u16),
    Divide(u16),
    Replace((u16, u16)),
}

#[inline]
pub fn replace_digit(mut n: u16, from: u16, to: u16) -> u16 {
    if n == 0 {
        return if from == 0 { to } else { 0 };
    }

    let mut result = 0;
    let mut multiplier = 1;

    while n > 0 {
        let digit = n % 10;
        let mapped = if digit == from { to } else { digit };
        result += mapped * multiplier;

        multiplier *= 10;
        n /= 10;
    }

    result
}

impl Instructions {
    fn execute(&self, input: u16) -> u16 {
        match self {
            Instructions::Backspace => input / 10,
            Instructions::Octal => {
                if input >= 4096 {
                    return 0;
                }
                return (input & 0x7) * 1
                    + ((input >> 3) & 0x7) * 10
                    + ((input >> 6) & 0x7) * 100
                    + ((input >> 9) & 0x7) * 1000
                    + ((input >> 12) & 0x7) * 10000;
            }
            Instructions::Push(value) => {
                if input >= 1000 {
                    return 0;
                }
                (input * 10) + value
            }
            Instructions::Multiply(value) => {
                let result = input as u32 * *value as u32;
                if result > 9999 {
                    return 0;
                }
                result as u16
            }
            Instructions::Divide(value) => input / value,
            Instructions::Replace((x, y)) => replace_digit(input, *x, *y), // Data::Backspace(i) => *i as u1
                                                                           // Data::Backspace(i) => *i as u16,
        }
    }
}
#[derive(PartialEq, Eq)]
enum NumberInstructions {
    Push,
    Multiply,
    Divide,
    Replace,
    None,
}

fn read_instruction(input: &str) -> Vec<Instructions> {
    let mut read_state = ReadState::Filler;

    let mut number: u16 = 0;

    let mut from_number: u16 = 0;

    let mut instructions: Vec<Instructions> = Vec::with_capacity(9);

    let mut awaiting_instruction = NumberInstructions::None;

    for c in input.chars() {
        match read_state {
            ReadState::Filler => match c {
                '[' => {
                    read_state = ReadState::Instruction;
                }
                _ => {}
            },
            ReadState::Instruction => match c {
                '0'..='9' => {
                    number = (number * 10) + (c.to_digit(10).unwrap() as u16);
                    if awaiting_instruction == NumberInstructions::None {
                        awaiting_instruction = NumberInstructions::Push;
                    }
                }
                'o' => {
                    instructions.push(Instructions::Octal);
                    read_state = ReadState::Filler
                }
                'b' => {
                    instructions.push(Instructions::Backspace);
                    read_state = ReadState::Filler
                }
                '*' => {
                    awaiting_instruction = NumberInstructions::Multiply;
                }
                '/' => {
                    awaiting_instruction = NumberInstructions::Divide;
                }
                '-' => {
                    awaiting_instruction = NumberInstructions::Replace;
                    from_number = number;
                    number = 0;
                }
                ']' => {
                    match awaiting_instruction {
                        NumberInstructions::Divide => {
                            instructions.push(Instructions::Divide(number));
                        }
                        NumberInstructions::Multiply => {
                            instructions.push(Instructions::Multiply(number));
                        }
                        NumberInstructions::Push => {
                            instructions.push(Instructions::Push(number));
                        }
                        NumberInstructions::Replace => {
                            instructions.push(Instructions::Replace((from_number, number)));
                        }
                        _ => {}
                    }
                    awaiting_instruction = NumberInstructions::None;
                    read_state = ReadState::Filler;
                    number = 0;
                }
                _ => {}
            },
        }
    }
    instructions
}

fn process_instructions_2(
    value: u16,
    instructions: &Vec<Instructions>,
    values: &mut [bool; 10000],
) {
    instructions.iter().for_each(|instruction| {
        let next = instruction.execute(value);
        if !values[next as usize] {
            values[next as usize] = true;
            process_instructions_2(next, instructions, values);
        }
    });
}

pub fn part1(input: &str) -> u64 {
    let mut values = [false; 10000];

    let instructions = read_instruction(input);

    let mut current_values = vec![0u16];
    let mut next_values = vec![0u16];

    values[0] = true;

    for _ in 0..3 {
        for &value in &current_values {
            for instruction in &instructions {
                let next = instruction.execute(value);
                if !values[next as usize] {
                    values[next as usize] = true;
                    next_values.push(next);
                }
            }
        }
        mem::swap(&mut current_values, &mut next_values);
        next_values.clear();
    }

    values
        .iter()
        .enumerate()
        .map(|(value, &is_hit)| is_hit as u64 * value as u64)
        .sum()
}

pub fn part2(input: &str) -> u64 {
    let mut values = [false; 10000];

    let instructions = read_instruction(input);

    values[0] = true;

    process_instructions_2(0, &instructions, &mut values);

    values
        .iter()
        .enumerate()
        .map(|(value, &is_hit)| is_hit as u64 * value as u64)
        .sum()
}

// Laptop only: ./aoc.sh test N
#[cfg(test)]
mod tests {
    #[allow(unused_imports)] // the benchmarks compile this module without the tests
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(TEST), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST), 35332647);
    }

    // Fill in once your answers are accepted, so refactors can't break them.
    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), 15355);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 43548514);
    }
}
