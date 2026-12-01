use criterion::{Criterion, criterion_group, criterion_main};
use std::fmt::Display;
use std::hint::black_box;

use aoc2025::utils;

pub fn benchmark<T: Display, P: Display>(
    crit: &mut Criterion,
    day: utils::Day,
    input: &str,
    first: fn(input: &str) -> T,
    second: fn(input: &str) -> P,
) {
    let day_num = day as i8;

    let mut group = crit.benchmark_group(&format!("day{day_num}"));

    group.bench_function("part1", |benchmark| {
        benchmark.iter(|| first(black_box(input)))
    });

    group.bench_function("part2", |benchmark| {
        benchmark.iter(|| second(black_box(input)))
    });
}

#[path = "../src/bin/day1/main.rs"]
mod day1;
fn day1(crit: &mut Criterion) {
    let details = day1::get_details();
    benchmark(crit, details.day, &details.input, day1::part1, day1::part2);
}

#[path = "../src/bin/day2/main.rs"]
mod day2;
fn day2(crit: &mut Criterion) {
    let details = day2::get_details();
    benchmark(crit, details.day, &details.input, day2::part1, day2::part2);
}

#[path = "../src/bin/day3/main.rs"]
mod day3;
fn day3(crit: &mut Criterion) {
    let details = day3::get_details();
    benchmark(crit, details.day, &details.input, day3::part1, day3::part2);
}

#[path = "../src/bin/day4/main.rs"]
mod day4;
fn day4(crit: &mut Criterion) {
    let details = day4::get_details();
    benchmark(crit, details.day, &details.input, day4::part1, day4::part2);
}

#[path = "../src/bin/day5/main.rs"]
mod day5;
fn day5(crit: &mut Criterion) {
    let details = day5::get_details();
    benchmark(crit, details.day, &details.input, day5::part1, day5::part2);
}

#[path = "../src/bin/day6/main.rs"]
mod day6;
fn day6(crit: &mut Criterion) {
    let details = day6::get_details();
    benchmark(crit, details.day, &details.input, day6::part1, day6::part2);
}

#[path = "../src/bin/day7/main.rs"]
mod day7;
fn day7(crit: &mut Criterion) {
    let details = day7::get_details();
    benchmark(crit, details.day, &details.input, day7::part1, day7::part2);
}

#[path = "../src/bin/day8/main.rs"]
mod day8;
fn day8(crit: &mut Criterion) {
    let details = day8::get_details();
    benchmark(crit, details.day, &details.input, day8::part1, day8::part2);
}

#[path = "../src/bin/day9/main.rs"]
mod day9;
fn day9(crit: &mut Criterion) {
    let details = day9::get_details();
    benchmark(crit, details.day, &details.input, day9::part1, day9::part2);
}

#[path = "../src/bin/day10/main.rs"]
mod day10;
fn day10(crit: &mut Criterion) {
    let details = day10::get_details();
    benchmark(
        crit,
        details.day,
        &details.input,
        day10::part1,
        day10::part2,
    );
}

criterion_group!(
    benches, day1, day2, day3, day4, day5, day6, day7, day8, day9, day10
);
criterion_main!(benches);
