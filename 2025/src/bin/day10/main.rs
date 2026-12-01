use aoc2025::utils;
use std::cmp::Reverse;
use std::fmt::Debug;
use std::option::Option;
use std::{
    cmp::{max, min},
    i64,
};
use std::{collections::HashSet, hash::Hash, time::Instant};
use std::{i32, u32};

const DAY_IDENTIFIER: utils::Day = utils::Day::Day10;

use std::hash::{DefaultHasher, Hasher};

fn calculate_hash<T: Hash>(t: &T) -> u64 {
    let mut s = DefaultHasher::new();
    t.hash(&mut s);
    s.finish()
}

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

// pub fn solve(start: u32, buttons: &mut Vec<u32>) -> u32 {
//     let mut starts: Vec<u32> = Vec::with_capacity(buttons.len());
//     let mut unrelated: Vec<u32> = Vec::with_capacity(buttons.len());

//     buttons.iter().for_each(|&button| {
//         if ((start & button) > 0) {
//             starts.push(button);
//         } else {
//             unrelated.push(button);
//         }
//     });

//     let mut iter = starts.iter();
//     let mut results: Vec<u32> = Vec::new();

//     for press in iter {
//         let mut solution = start;
//         let mut count = 1;

//         solution ^= press;

//         if solution == 0 {
//             return 1;
//         }

//         //   if let Some(next_press) = unrelated_iter.next() {
//         //         solution ^= next_press;
//         //     } else {
//         //         break;
//         //     }

//         if solution & start != 0 {
//             let sub_iter = iter.clone();
//             for sub_press in sub_iter {
//                 count += 1;
//                 solution ^= press;
//             }
//         }

//         let mut unrelated_iter = unrelated.iter();

//         while solution != 0 {
//             if solution & start == 0 {
//                 if let Some(next_press) = unrelated_iter.next() {
//                     solution ^= next_press;
//                 } else {
//                     break;
//                 }
//             }
//             break;
//         }

//         // let sub = iter.clone();
//     }
//     return 0;
// }

pub fn part1(input: &str) -> u32 {
    let mut result: u32 = 0;
    for line in input.lines() {
        let lines: Vec<&str> = line.split(" ").collect();

        if lines.len() < 3 {
            continue;
        }

        let first = lines[0];

        let start: u32 = first.chars().rev().fold(0, |acc, c| match c {
            '.' => acc << 1,
            '#' => (acc << 1) | 1,
            _ => acc,
        });

        let buttons: Vec<u32> = lines[1..lines.len() - 1]
            .iter()
            .map(|&b| {
                b.chars().fold(0, |acc, c| match c {
                    '0'..='9' => acc | (1 << c.to_digit(10).unwrap()),
                    _ => acc,
                })
            })
            .collect();

        let mut solutions: HashSet<u32> = HashSet::with_capacity(buttons.len() * buttons.len());
        let mut next: HashSet<u32> = HashSet::with_capacity(buttons.len() * buttons.len());
        solutions.insert(start);
        let mut checked: HashSet<u32> = HashSet::with_capacity(buttons.len() * buttons.len());

        let mut count: u32 = 0;
        let mut exit = false;

        // let s = Instant::now();

        while !exit {
            count += 1;
            for &solution in solutions.iter().filter(|&s| {
                let result = !checked.contains(s);
                checked.insert(*s);
                return result;
            }) {
                if buttons
                    .iter()
                    .filter(|&button| solution & button != 0)
                    .any(|&button| {
                        match solution ^ button {
                            0 => return true,
                            value => {
                                next.insert(value);
                                return false;
                            }
                        };
                    })
                {
                    result += count;
                    exit = true;
                    break;
                }
            }
            std::mem::swap(&mut solutions, &mut next);
            next.clear();
        }
        // let f = s.elapsed();
        // if (f.as_micros() > 75) {
        //     println!("{line}");
        // }
        // println!("Elapsed: {f:?} {count} {}", checked.len());
    }

    return result;
}

struct Joltage {
    values: Vec<u32>,
}

impl Joltage {
    pub fn new(input: &str) -> Self {
        Self {
            values: input[1..input.len() - 1]
                .split(",")
                .map(|value| value.parse::<u32>().unwrap())
                .collect(),
        }
    }
    fn active(&self) -> bool {
        return self.values.iter().any(|&v| v > 0);
    }
    fn can_apply(&self, button: &Button) -> bool {
        return !button
            .positions
            .iter()
            .any(|&b| self.values[b as usize] == 0);
    }

    // fn can_solve(&self, buttons: &[Button]) -> bool {
    //     return self
    //         .values
    //         .iter()
    //         .enumerate()
    //         .filter(|(_, v)| **v != 0)
    //         .all(|(i, _)| buttons.iter().any(|b| b.positions.contains(&i)));
    //     //buttons.iter().any(button.positions.iter().any(|&b| self.values[b] == 0)
    // }

    fn can_solve(&self, buttons: &[Button]) -> bool {
        let mut solvable: Vec<bool> = self.values.iter().map(|&f| f == 0).collect();
        let mut solved = self.values.len();

        for button in buttons {
            if button
                .positions
                .iter()
                .all(|&p| self.values[p as usize] > 0)
            {
                button
                    .positions
                    .iter()
                    .for_each(|&p| solvable[p as usize] = true);
                // solved -= button.positions.iter().fold(0, |acc, &p| {
                //     if !solvable[p] {
                //         solvable[p] = true;
                //         acc + 1
                //     } else {
                //         acc
                //     }
                // });
            }
            // if solved == 0 {
            //     return true;
            // }
        }
        // println!("Solvable result: {solvable:?}");
        return solvable.iter().all(|s| *s);
    }

    fn add(&mut self, button: &Button) {
        for &b in &button.positions {
            self.values[b as usize] += 1;
        }
    }
    fn apply(&mut self, button: &Button) -> u32 {
        let min = button
            .positions
            .iter()
            .map(|&b| self.values[b as usize])
            .min()
            .unwrap();
        if min == 0 {
            return 0;
        }

        for &b in &button.positions {
            self.values[b as usize] -= min;
        }
        return min;
    }
}

impl Clone for Joltage {
    fn clone(&self) -> Self {
        Self {
            values: self.values.clone(),
        }
    }
}

#[derive(Debug)]
struct Button {
    positions: Vec<u32>,
}

impl Button {
    pub fn new(input: &str) -> Self {
        Self {
            positions: input[1..input.len() - 1]
                .split(",")
                .map(|value| value.parse::<u32>().unwrap())
                .collect(),
        }
    }
}

fn process_sequence(
    count: &mut u32,
    joltage: &Joltage,
    buttons: &Vec<Button>,
    lower: usize,
    upper: usize,
    offset: u32,
) -> bool {
    for i in lower..upper {
        let mut active = joltage.clone();

        if !active.can_solve(&buttons[i..upper]) {
            return false;
            // continue;
        }

        let button = &buttons[i];

        let mut active_count = active.apply(button);

        if active_count + offset > *count {
            return true;
        }

        if !active.active() {
            *count = min(active_count + offset, *count);
            return true;
        }

        let next = i + 1;

        if next == upper {
            return false;
        }

        while active_count > 0 && !buttons[next..upper].iter().any(|b| active.can_apply(b)) {
            active_count -= 1;
            active.add(button);
        }

        if active_count == 0 {
            continue;
        };

        let mut iteration = 0;

        while !process_sequence(count, &active, buttons, next, upper, active_count + offset)
            && active_count > 0
        {
            active.add(button);
            active_count -= 1;
            if iteration == 0 && !active.can_solve(&buttons[next..upper]) {
                return false;
            }
            iteration += 1;
        }
        // if active_count > 0 {
        //     return true;
        // };
    }

    return false;
}

fn print_matrix<T: Debug>(matrix: Vec<Vec<T>>) {
    // Iterate over each inner vector (row)
    for row in &matrix {
        // Iterate over each element in the current row
        for element in row {
            // Print the element followed by a space
            print!("{:?} ", element);
        }
        // Print a newline character after each row is complete
        println!();
    }
}

fn smart_reduce(matrix: &mut Vec<[u32; 2]>) -> bool {
    let mut reduced = false;
    let mut to_instert: Vec<[u32; 2]> = Vec::new();
    matrix.sort_by_key(|f| f[1]);
    for x in 0..matrix.len() - 1 {
        let last = matrix[x];

        if last[0] == 0 || last[0].count_ones() == 0 {
            continue;
        }

        let mut similar: Vec<&[u32; 2]> = matrix[1 + x..matrix.len()]
            .iter()
            .filter(|r| r[0] & last[0] > 0)
            .collect();
        similar.sort_by_key(|f| f[1]);

        if similar.len() == 0 {
            continue;
        }
        reduced = true;
        let largest = similar.last().unwrap();
        let next_binary = last[0] & largest[0];
        let previous_binary = matrix[x][0] ^ next_binary;
        let mut next_value = min(last[1], largest[1]);

        // println!("{previous_binary:b},{next_binary:b}");

        // let mut safety_search: Vec<&[u32; 2]> = matrix[1 + x..matrix.len()]
        //     .iter()
        //     .filter(|r| r[0] & previous_binary > 0)
        //     .collect();
        // safety_search.sort_by_key(|f| f[1]);

        // if safety_search.len() > 0 {
        //     let safety = safety_search.first().unwrap();
        //     println!(
        //         "Found a safety: updated value: {next_value} - {} to {}",
        //         safety[1],
        //         next_value - safety[1]
        //     );
        //     next_value -= safety[1];
        // }

        matrix[x][0] = previous_binary;
        matrix[x][1] -= next_value;

        to_instert.push([next_binary, next_value]);
        break;
    }
    for element in &to_instert {
        matrix.push(*element);
    }
    return reduced;
}

// println!("{previous_binary:b},{next_binary:b}");

// let mut safety_search: Vec<&[i32; 2]> = self.data[1 + x..self.data.len()]
//     .iter()
//     .filter(|r| r[0] & previous_binary > 0)
//     .collect();
// safety_search.sort_by_key(|f| f[1]);

// if safety_search.len() > 0 {
//     let safety = safety_search.first().unwrap();
//     println!(
//         "Found a safety: updated value: {next_value} - {} to {}",
//         safety[1],
//         next_value - safety[1]
//     );
//     next_value -= safety[1];
// }

type MatrixData = Vec<[i32; 2]>;

struct Matrix {
    data: MatrixData,
    splits: Vec<(MatrixData, (i32, Vec<i32>))>,
}

struct SplitState {
    data: MatrixData,
}

impl Matrix {
    pub fn new(joltage: &Joltage, buttons: &Vec<Button>) -> Self {
        let mut matrix: MatrixData = Vec::with_capacity(joltage.values.len());
        let mut index = 0;

        for &jolts in &joltage.values {
            matrix.push([
                buttons.iter().fold(0, |acc, b| {
                    (acc << 1) + if b.positions.contains(&index) { 1 } else { 0 }
                }),
                jolts as i32,
            ]);
            index += 1;
        }
        Self {
            data: matrix,
            splits: Vec::new(),
        }
    }

    fn simple_reduce(&mut self) -> bool {
        self.data.sort();
        self.data.dedup();

        let mut reduced = false;
        for x in 0..self.data.len() - 1 {
            let last = self.data[x];
            if last[0] == 0 {
                continue;
            }
            for y in (1 + x)..self.data.len() {
                if last[0] & self.data[y][0] == last[0] {
                    let current = self.data[y];
                    // println!(
                    //     "reducing {:b} - {} by {:b} - {} to {:b} - {}",
                    //     current[0],
                    //     current[1],
                    //     last[0],
                    //     last[1],
                    //     current[0] ^ last[0],
                    //     current[1] - last[1],
                    // );
                    reduced = true;
                    self.data[y][0] ^= last[0];
                    self.data[y][1] -= last[1];
                }
            }
        }
        return reduced;
    }

    fn print(&self, message: &str) {
        println!("{message}");

        for row in &self.data {
            print!("{:#16b} - {:?} {}", row[0], row[0].count_ones(), row[1]);
            println!();
        }
    }

    fn calculate_splits(&self) -> Vec<(i32, Vec<i32>)> {
        // self.data.sort();
        let mut splits: Vec<(i32, Vec<i32>)> = Vec::with_capacity(self.data.len());
        for x in (1..self.data.len()).rev() {
            let last = self.data[x];

            if last[0] == 0 || last[0].count_ones() == 0 {
                continue;
            }

            let mut similar: Vec<&[i32; 2]> = self.data[0..x]
                .iter()
                .rev()
                .filter(|r| r[0] & last[0] > 0)
                .collect();
            similar.sort_by_key(|f| f[1]);

            if similar.len() == 0 {
                continue;
            }

            let largest = similar.last().unwrap();
            let next_binary = last[0] & largest[0];
            let previous_binary = self.data[x][0] ^ next_binary;

            println!("Similar: {:?}", similar);

            println!(
                "Splitting {:b} - {} to {:b} and {:b} ",
                last[0], last[1], previous_binary, next_binary,
            );

            let mut values = self.calculate_safe_range(
                min(last[1], similar[0][1]),
                next_binary,
                previous_binary,
                last[0],
            );

            if values.len() == 0 {
                continue;
            }

            splits.push((last[0], values));
        }

        return splits;
        // self.data.sort();
    }

    fn calculate_safe_range(&self, available: i32, x: i32, y: i32, exclude: i32) -> Vec<i32> {
        let mut max_x_search: Vec<&[i32; 2]> = self
            .data
            .iter()
            .filter(|v: &&[i32; 2]| v[0] != exclude && v[0] & x > 0)
            .collect();
        max_x_search.sort_by_key(|f| f[1]);
        max_x_search.reverse();

        let mut max_y_search: Vec<&[i32; 2]> = self
            .data
            .iter()
            .filter(|v: &&[i32; 2]| v[0] != exclude && v[0] & y > 0)
            .collect();
        max_y_search.sort_by_key(|f| f[1]);
        max_y_search.reverse();

        let mut max_x = -1;
        let mut max_y = -1;

        if max_x_search.len() > 0 {
            max_x = min(max_x_search[0][1], available);
        }

        if max_y_search.len() > 0 {
            max_y = max(max_y_search[0][1], available);
        } else {
            max_y = max_x;
        }

        if max_x < available && max_y < available {
            return Vec::new();
        }

        let range = min(max_x, max_y);

        println!("Attempting {available} to vec for size: {range} - {max_x} to {max_y}");
        println!("For binary: {:b} - {}", x | y, available);

        let mut result: Vec<i32> = Vec::with_capacity(range as usize);
        result.push(max_x);
        // result.push(if max_x >= max_y {
        //     max_x - max_y
        // } else {
        //     max_y - max_x
        // });
        result.push(0);

        for i in 1..range - 1 {
            result.push(max_x - i);
        }

        result.reverse();

        println!("Values: {:?}", result);

        return result;
    }

    fn smart_reduce(&mut self, optional_values: Option<Vec<i32>>) -> bool {
        self.data.sort();
        for x in (1..self.data.len()).rev() {
            let last = self.data[x];

            if last[0] == 0 || last[0].count_ones() == 0 {
                continue;
            }

            let mut similar: Vec<&[i32; 2]> = self.data[0..x]
                .iter()
                .rev()
                .filter(|r| r[0] & last[0] > 0)
                .collect();
            similar.sort_by_key(|f| f[1]);

            if similar.len() == 0 {
                continue;
            }

            let largest = similar.last().unwrap();
            let next_binary = last[0] & largest[0];
            let previous_binary = self.data[x][0] ^ next_binary;
            let next;

            println!("Similar: {:?}", similar);

            println!(
                "Splitting {:b} - {} to {:b} and {:b} ",
                last[0], last[1], previous_binary, next_binary,
            );
            match optional_values {
                Some(mut values) => {
                    next = values.pop();
                    println!("values remaining: {} {:?}", values.len(), values);
                    self.splits.push((self.data.clone(), values));
                }
                None => {
                    let mut values = self.calculate_safe_range(
                        min(last[1], similar[0][1]),
                        next_binary,
                        previous_binary,
                        last[0],
                    );

                    if values.len() == 0 {
                        continue;
                    }

                    next = values.pop();
                    self.splits.push((self.data.clone(), values));
                }
            }

            match next {
                Some(next_value) => {
                    self.data[x][0] = previous_binary;
                    self.data[x][1] -= next_value;

                    self.data.insert(
                        if next_binary > previous_binary {
                            x
                        } else {
                            x + 1
                        },
                        [next_binary, next_value],
                    );
                    self.data.sort();
                }
                None => {
                    println!("HAD A FAILED POP!");
                }
            }

            return true;
        }
        self.data.sort();
        return false;
    }

    fn get_next_value(&mut self) -> Option<Vec<i32>> {
        while let Some(next) = self.splits.pop() {
            println!("Getting next value: {:?} - {:?}", next.0, next.1);
            if next.1.len() > 0 {
                self.data = next.0;
                return Option::Some(next.1);
            }
        }
        println!("Failed to get a next value");
        return Option::None;
    }

    pub fn solve(&mut self) {
        let mut potential_values: Option<Vec<i32>> = Option::None;
        while self.simple_reduce() {}

        self.print("Beginning");

        while self.smart_reduce(potential_values) {
            // potential_values = Option::None;
            // self.print("Smart Reduce Step");
            while self.simple_reduce() {}
            // self.print("Simple Reduce Step");

            // println!("Checking hash: {}", calculate_hash(&self.data));
            let optional_negative = self.data.iter().filter(|r| r[1] < 0).last();

            match optional_negative {
                Some(_) => {
                    self.print("Found a negative");
                    potential_values = self.get_next_value();
                    // println!("Found a negative {}", negative[1]);
                }
                None => {
                    potential_values = Option::None;
                }
            }
        }

        self.data.sort();

        // for row in &self.data {
        //     print!("{:#16b} - {:?} {}", row[0], row[0].count_ones(), row[1]);
        //     println!();
        // }
    }
}

// impl Clone for Matrix {
//     fn clone(&self) -> Self {
//         Self {
//             data: self.data.clone(),
//         }
//     }
// }

pub fn part2(input: &str) -> i32 {
    let mut result: i32 = 0;
    for line in input.lines() {
        let lines: Vec<&str> = line.split(" ").collect();

        if lines.len() < 3 {
            continue;
        }

        let last = lines[lines.len() - 1];

        let mut joltage = Joltage::new(last);

        let mut buttons: Vec<Button> = lines[1..lines.len() - 1]
            .iter()
            .map(|&b| Button::new(b))
            .collect();

        buttons.sort_by_key(|f| Reverse(f.positions.len()));

        let mut matrix = Matrix::new(&joltage, &buttons);

        println!("{line}");

        matrix.solve();

        result += matrix.data.iter().fold(0, |acc, d| acc + d[1]);

        // let mut matrix: Vec<[u32; 2]> = Vec::with_capacity(joltage.values.len());
        // let mut index = 0;

        // for &jolts in &joltage.values {
        //     matrix.push([
        //         buttons.iter().fold(0, |acc, b| {
        //             (acc << 1) + if b.positions.contains(&index) { 1 } else { 0 }
        //         }),
        //         jolts,
        //     ]);
        //     index += 1;
        // }

        // println!("After Smart");

        // for row in &matrix {
        //     print!("{:#16b} - {:?} {}", row[0], row[0].count_ones(), row[1]);
        //     println!();
        // }
        // println!("{:#?}", matrix);
        // let upper = buttons.len();
        // let mut count: u32 = u32::MAX;
        // if process_sequence(&mut count, &mut joltage, &buttons, 0, upper, 0) {
        //     println!("Find sequence for {line} {count}");
        // } else {
        //     println!("Canjnot Find sequence for {line} {count}");
        // }

        // // // let s = Instant::now();

        // // for i in 0..upper {
        // //     let mut active = joltage.clone();
        // //     let sequence_count = process_sequence(&mut active, &buttons, i, upper);
        // //     if !active.active() {
        // //         // println!("FOUND {sequence_count}");
        // //         count = min(sequence_count, count);
        // //     }
        // // }
        // // println!("Found {count} for {line}");

        // // let count = process_sequence(&mut joltage, &buttons, 0, upper);

        // result += count;
        // let f = s.elapsed();
        // if (f.as_micros() > 75) {
        //     println!("{line}");
        // }
        // println!("Elapsed: {f:?} {count} {}", checked.len());
    }

    return result;
}

/*
let mut result: u32 = 0;
   for line in input.lines() {
       let lines: Vec<&str> = line.split(" ").collect();

       if lines.len() < 3 {
           continue;
       }

       let last = lines[lines.len() - 1];

       let mut joltage = Joltage::new(last);

       let mut buttons: Vec<Button> = lines[1..lines.len() - 1]
           .iter()
           .map(|&b| Button::new(b))
           .collect();

       buttons.sort_by_key(|f| Reverse(f.positions.len()));

       let upper = buttons.len();
       let mut count: u32 = u32::MAX;
       if process_sequence(&mut count, &mut joltage, &buttons, 0, upper, 0) {
           println!("Find sequence for {line} {count}");
       } else {
           println!("Canjnot Find sequence for {line} {count}");
       }

       // // let s = Instant::now();

       // for i in 0..upper {
       //     let mut active = joltage.clone();
       //     let sequence_count = process_sequence(&mut active, &buttons, i, upper);
       //     if !active.active() {
       //         // println!("FOUND {sequence_count}");
       //         count = min(sequence_count, count);
       //     }
       // }
       // println!("Found {count} for {line}");

       // let count = process_sequence(&mut joltage, &buttons, 0, upper);

       result += count;
       // let f = s.elapsed();
       // if (f.as_micros() > 75) {
       //     println!("{line}");
       // }
       // println!("Elapsed: {f:?} {count} {}", checked.len());
   }

   return result; */

/*

fn smart_reduce(&mut self, max_allowed: i32) -> bool {
    // let before = sel
    self.data.sort_by_key(|f| f[1]);
    for x in 0..self.data.len() - 1 {
        let last = self.data[x];

        if last[0] == 0 || last[0].count_ones() == 0 {
            continue;
        }

        let mut similar: Vec<&[i32; 2]> = self.data[1 + x..self.data.len()]
            .iter()
            .filter(|r| r[0] & last[0] > 0)
            .collect();
        similar.sort_by_key(|f| f[1]);

        if similar.len() == 0 {
            continue;
        }

        self.splits.push(self.data.clone());

        let largest = similar.last().unwrap();
        let next_binary = last[0] & largest[0];
        let previous_binary = self.data[x][0] ^ next_binary;
        let mut next_value = (min(max_allowed, min(last[1], largest[1])));

        let mut safety_search: Vec<&[i32; 2]> = self.data[1 + x..self.data.len()]
            .iter()
            .filter(|r| r[0] & previous_binary > 0)
            .collect();
        safety_search.sort_by_key(|f| f[1]);

        if safety_search.len() > 0 {
            let safety = safety_search.first().unwrap();
            if (safety[1] < next_value) {
                println!(
                    "Found a safety: updated value: {next_value} - {} to {}",
                    safety[1],
                    next_value - safety[1]
                );
                next_value -= safety[1];
            }
        }

        println!(
            "Splitting {:b} - {} to {:b} - {} and {:b} - {}",
            last[0],
            last[1],
            previous_binary,
            last[1] - next_value,
            next_binary,
            next_value
        );

        self.data[x][0] = previous_binary;
        self.data[x][1] -= next_value;

        self.data.insert(
            if next_binary > previous_binary {
                x
            } else {
                x + 1
            },
            [next_binary, next_value],
        );
        self.data.sort();
        return true;
    }
    self.data.sort();
    return false;
} */
