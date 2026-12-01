//! Criterion benchmarks, run on the laptop: `./aoc.sh bench` (all days) or
//! `./aoc.sh bench 3`. Every `src/bin/dayN` is picked up automatically by
//! build.rs; each day's `main.rs` is compiled in as a module, as in 2025.

use criterion::{Criterion, criterion_group, criterion_main};
use std::fmt::Display;
use std::hint::black_box;

pub fn benchmark<T: Display, P: Display>(
    crit: &mut Criterion,
    day: &str,
    input: &str,
    first: fn(input: &str) -> T,
    second: fn(input: &str) -> P,
) {
    let mut group = crit.benchmark_group(day);

    group.bench_function("part1", |benchmark| {
        benchmark.iter(|| first(black_box(input)))
    });

    group.bench_function("part2", |benchmark| {
        benchmark.iter(|| second(black_box(input)))
    });
}

// `mod dayN;` + `fn dayN(&mut Criterion)` for every day, and `benches`.
include!(concat!(env!("OUT_DIR"), "/bench_days.rs"));

criterion_main!(benches);
