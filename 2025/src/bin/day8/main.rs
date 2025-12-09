use core::f64;
use std::collections::HashSet;

use aoc2025::utils;

const DAY_IDENTIFIER: utils::Day = utils::Day::Day8;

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
#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
    z: f64,
}
impl Point {
    fn distance(&self, other: &Point) -> f64 {
        ((other.x - self.x).powi(2) + (other.y - self.y).powi(2) + (other.z - self.z).powi(2))
            .sqrt()
    }

    pub fn new(line: &str) -> Self {
        let values: Vec<f64> = line
            .split(",")
            .map(|value| value.parse::<f64>().unwrap())
            .collect();

        if values.len() < 3 {
            return Self {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            };
        }
        return Self {
            x: values[0],
            y: values[1],
            z: values[2],
        };
    }
}

pub fn part1(input: &str) -> u32 {
    let lines = input.lines();

    let size = lines.count();

    let mut points: Vec<Point> = Vec::with_capacity(size);

    for line in input.lines() {
        points.push(Point::new(line));
    }

    let mut distance_size = 0;

    for i in 1..size {
        distance_size += i;
    }

    let mut distances: Vec<(usize, usize, f64)> = Vec::with_capacity(distance_size);

    for x_index in 0..size {
        if x_index == size - 1 {
            break;
        }
        for y_index in x_index + 1..size {
            distances.push((x_index, y_index, points[x_index].distance(&points[y_index])));
        }
    }

    distances.sort_by(|x, y| f64::total_cmp(&x.2, &y.2));

    let mut groups: Vec<HashSet<usize>> = Vec::new();

    let max_connections = if size <= 20 { 10 } else { 1000 };

    for i in 0..max_connections {
        let (x_index, y_index, _) = &distances[i];
        let mut index_to_remove = -1;
        {
            let mut found: Vec<(usize, &mut HashSet<usize>)> = groups
                .iter_mut()
                .enumerate()
                .filter(|(i, g)| g.contains(x_index) || g.contains(y_index))
                .collect();

            match found.len() {
                x if x > 1 => {
                    let (main, rest) = found.split_at_mut(1);
                    main[0].1.extend(rest[0].1.iter());
                    index_to_remove = rest[0].0 as i32;
                }
                1 => {
                    found[0].1.insert(*x_index);
                    found[0].1.insert(*y_index);
                }
                _ => groups.push(HashSet::from([*x_index, *y_index])),
            }
        }

        if index_to_remove > -1 {
            groups.remove(index_to_remove as usize);
        }

        index_to_remove = -1;
    }

    groups.sort_by_key(|set| set.len());

    let upper = groups.len() - 1;

    return groups[upper].len() as u32
        * groups[upper - 1].len() as u32
        * groups[upper - 2].len() as u32;
}

pub fn part2(input: &str) -> u64 {
    let lines = input.lines();

    let size = lines.count();

    let mut points: Vec<Point> = Vec::with_capacity(size);

    for line in input.lines() {
        points.push(Point::new(line));
    }

    let mut distance_size = 0;

    for i in 1..size {
        distance_size += i;
    }

    let mut distances: Vec<(usize, usize, f64)> = Vec::with_capacity(distance_size);

    for x_index in 0..size {
        if x_index == size - 1 {
            break;
        }
        for y_index in x_index + 1..size {
            distances.push((x_index, y_index, points[x_index].distance(&points[y_index])));
        }
    }

    distances.sort_by(|x, y| f64::total_cmp(&x.2, &y.2));

    let mut groups: Vec<HashSet<usize>> = Vec::new();

    let mut last_x: usize = 0;
    let mut last_y: usize = 0;

    for i in 0..distances.len() {
        let (x_index, y_index, _) = &distances[i];
        let mut index_to_remove = -1;
        {
            let mut found: Vec<(usize, &mut HashSet<usize>)> = groups
                .iter_mut()
                .enumerate()
                .filter(|(i, g)| g.contains(x_index) || g.contains(y_index))
                .collect();

            match found.len() {
                x if x > 1 => {
                    let (main, rest) = found.split_at_mut(1);
                    main[0].1.extend(rest[0].1.iter());
                    index_to_remove = rest[0].0 as i32;
                }
                1 => {
                    found[0].1.insert(*x_index);
                    found[0].1.insert(*y_index);
                }
                _ => groups.push(HashSet::from([*x_index, *y_index])),
            }
        }

        if index_to_remove > -1 {
            groups.remove(index_to_remove as usize);
        }

        index_to_remove = -1;

        last_x = *x_index;
        last_y = *y_index;

        if groups.len() == 1 && groups[0].len() == size {
            break;
        }
    }

    return points[last_x].x as u64 * points[last_y].x as u64;
}
