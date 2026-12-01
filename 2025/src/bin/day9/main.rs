use aoc2025::utils;
use std::{
    cmp::{max, min},
    i64,
};

const DAY_IDENTIFIER: utils::Day = utils::Day::Day9;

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

struct Point {
    x: i64,
    y: i64,
}

/**
*    let coords: Vec<Point> = input
       .lines()
       .map(|line| {
           let mut values = line.split(',');
           return Point {
               x: values.next().unwrap().parse::<i64>().unwrap(),
               y: values.next().unwrap().parse::<i64>().unwrap(),
           };
       })
       .collect();

   let mut max: i64 = 0;

   for a in 0..coords.len() - 1 {
       for b in a..coords.len() {
           max = std::cmp::max(
               max,
               ((coords[a].x - coords[b].x).abs() + 1) * ((coords[a].y - coords[b].y).abs() + 1),
           )
       }
   }
*/

pub fn part1(input: &str) -> i64 {
    let coords: Vec<Point> = input
        .lines()
        .map(|line| {
            let mut values = line.split(',');
            return Point {
                x: values.next().unwrap().parse::<i64>().unwrap(),
                y: values.next().unwrap().parse::<i64>().unwrap(),
            };
        })
        .collect();

    let mut max: i64 = 0;

    let mut iter = coords.iter();

    while let Some(Point { x: ax, y: ay }) = iter.next() {
        for Point { x: bx, y: by } in iter.clone() {
            max = std::cmp::max(max, ((ax - bx).abs() + 1) * ((ay - by).abs() + 1));
        }
    }
    return max;
}

enum LineDirection {
    Horizontal,
    Vertical,
    Unknown,
}

struct Line {
    start: i64,
    end: i64,
    position: i64,
    direction: LineDirection,
}

pub fn part2(input: &str) -> i64 {
    let coords: Vec<Point> = input
        .lines()
        .map(|line| {
            let mut values = line.split(',');
            return Point {
                x: values.next().unwrap().parse::<i64>().unwrap(),
                y: values.next().unwrap().parse::<i64>().unwrap(),
            };
        })
        .collect();

    let mut last = Point { x: 0, y: 0 };

    {
        let temp = coords.last().unwrap();
        last.x = temp.x;
        last.y = temp.y;
    }

    let mut horizontal_lines: Vec<Line> = coords
        .iter()
        .map(|&Point { x, y }| {
            let line = match last.x {
                x => Line {
                    start: min(y, last.y),
                    end: max(y, last.y),
                    position: x,
                    direction: LineDirection::Vertical,
                },
                y => Line {
                    start: min(x, last.x),
                    end: max(x, last.x),
                    position: y,
                    direction: LineDirection::Horizontal,
                },
                _ => Line {
                    start: 0,
                    end: 0,
                    position: 0,
                    direction: LineDirection::Unknown,
                },
            };

            last.x = x;
            last.y = y;
            return line;
        })
        .filter(|line| match line.direction {
            LineDirection::Horizontal => true,
            _ => false,
        })
        .collect();

    horizontal_lines.sort_by_key(|line| line.position);

    let mut iter = horizontal_lines.iter();

    while let Some(Line {
        start: left,
        end: right,
        position: _,
        direction: _,
    }) = iter.next()
    {
        let mut backtrace = iter.clone().rev();
        backtrace.next();

        for line in backtrace {

            // value.0 <= sequence.1 && value.1 >= sequence.0
        }
    }
    return 0;
}

/*
let mut min_x_max_y = Point { x: i64::MAX, y: 0 };
   let mut max_x_min_y = Point { x: 0, y: i64::MAX };

   let mut min_x_min_y = Point {
       x: i64::MAX,
       y: i64::MAX,
   };
   let mut max_x_max_y = Point { x: 0, y: 0 };

   let mut min_y_max_x = Point { x: 0, y: i64::MAX };
   let mut max_y_min_x = Point { x: i64::MAX, y: 0 };

   let mut min_y_min_x = Point {
       x: i64::MAX,
       y: i64::MAX,
   };
   let mut max_y_max_x = Point { x: 0, y: 0 };

   let coords: Vec<Point> = input
       .lines()
       .map(|line| {
           let mut values = line.split(',');
           let x = values.next().unwrap().parse::<i64>().unwrap();
           let y = values.next().unwrap().parse::<i64>().unwrap();

           if x < min_x_min_y.x {
               min_x_min_y.x = x;
               min_x_min_y.y = y;
           } else if x == min_x_min_y.x && y < min_x_min_y.y {
               min_x_min_y.y = y;
           }

           if y < min_y_min_x.y {
               min_y_min_x.x = x;
               min_y_min_x.y = y;
           } else if x == min_y_min_x.x && x < min_y_min_x.x {
               min_y_min_x.x = x;
           }

           if x > max_x_max_y.x {
               max_x_max_y.x = x;
               max_x_max_y.y = y;
           } else if x == max_x_max_y.x && y > max_x_max_y.y {
               max_x_max_y.y = y;
           }

           if y > max_y_max_x.y {
               max_y_max_x.x = x;
               max_y_max_x.y = y;
           } else if x == max_y_max_x.x && x > max_y_max_x.x {
               max_y_max_x.x = x;
           }

           if x < min_x_max_y.x {
               min_x_max_y.x = x;
               min_x_max_y.y = y;
           } else if x == min_x_max_y.x && y > min_x_max_y.y {
               min_x_max_y.y = y;
           }

           if y < min_y_max_x.y {
               min_y_max_x.x = x;
               min_y_max_x.y = y;
           } else if x == min_y_max_x.x && x > min_y_max_x.x {
               min_y_max_x.x = x;
           }

           if x > max_x_min_y.x {
               max_x_min_y.x = x;
               max_x_min_y.y = y;
           } else if x == max_x_min_y.x && y < max_x_min_y.y {
               max_x_min_y.y = y;
           }

           if y > max_y_min_x.y {
               max_y_min_x.x = x;
               max_y_min_x.y = y;
           } else if x == max_y_min_x.x && x < max_y_min_x.x {
               max_y_min_x.x = x;
           }

           return Point { x: x, y: y };
       })
       // .filter(|p| p.x > )
       .collect();

   let mut max: i64 = 0;

   let test = [
       min_x_min_y,
       min_x_max_y,
       max_x_max_y,
       max_x_min_y,
       min_y_min_x,
       min_y_max_x,
       max_y_max_x,
       max_y_min_x,
   ];

   for a in 0..test.len() - 1 {
       for b in a..test.len() {
           max = std::cmp::max(
               max,
               ((test[a].x - test[b].x).abs() + 1) * ((test[a].y - test[b].y).abs() + 1),
           )
       }
   }

   // max = std::cmp::max(
   //     max,
   //     ((min_x.x - max_x.x).abs() + 1) * ((min_x.y - max_x.y).abs() + 1),
   // );

   // max = std::cmp::max(
   //     max,
   //     ((min_x.x - max_y.x).abs() + 1) * ((min_x.y - max_y.y).abs() + 1),
   // );

   // max = std::cmp::max(
   //     max,
   //     ((min_y.x - max_x.x).abs() + 1) * ((min_y.y - max_x.y).abs() + 1),
   // );

   // max = std::cmp::max(
   //     max,
   //     ((min_y.x - max_y.x).abs() + 1) * ((min_y.y - max_y.y).abs() + 1),
   // );

   //2529740224
   //4759531084 */
